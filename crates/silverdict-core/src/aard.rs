//! Aard2 (.aar) dictionary format support, ported from `aard.cc`.
//!
//! .aar layout (all integers big-endian):
//!   - header (signature "aard", version, uuid, volume info, metaLength,
//!     wordsCount, articleOffset, format markers)
//!   - metadata: metaLength bytes of bzip2/zlib/plain JSON with keys:
//!     title, description, version, copyright, index_language, article_language
//!   - word index: wordsCount * (u32 wordOffset, u32[/u64] articleOffset)
//!   - words: u16 length-prefixed UTF-8 strings
//!   - articleOffset points at the articles region; each article is
//!     u32 size + bzip2/zlib/plain bytes, content being JSON
//!     (["<html>"] or {"r": "<url>"})

use crate::folding;
use crate::htmlescape;
use crate::index_cache;
use crate::{Article, ArticleKind, Bytes, Cancel, DictError, DictInfo, DictResult, Dictionary, EntryId, Hit, LookupMode, Query};
use std::fmt;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

#[derive(Debug)]
pub enum AardError {
    NotAardFile(PathBuf),
    UnsupportedIndexFormat,
    MetadataMissing(PathBuf),
    Corrupt(String),
    Io(std::io::Error),
}

impl fmt::Display for AardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AardError::NotAardFile(p) => write!(f, "not a supported .aar file: {}", p.display()),
            AardError::UnsupportedIndexFormat => write!(f, "unsupported .aar index format"),
            AardError::MetadataMissing(p) => write!(f, "no metadata in {}", p.display()),
            AardError::Corrupt(msg) => write!(f, "corrupt dictionary data: {msg}"),
            AardError::Io(e) => write!(f, "i/o error: {e}"),
        }
    }
}

impl std::error::Error for AardError {}

impl From<std::io::Error> for AardError {
    fn from(e: std::io::Error) -> Self {
        AardError::Io(e)
    }
}

fn u16_be(bytes: &[u8]) -> u16 {
    u16::from_be_bytes(bytes[..2].try_into().unwrap())
}
fn u32_be(bytes: &[u8]) -> u32 {
    u32::from_be_bytes(bytes[..4].try_into().unwrap())
}
fn u64_be(bytes: &[u8]) -> u64 {
    u64::from_be_bytes(bytes[..8].try_into().unwrap())
}

const HEADER_SIZE: usize = 4 + 40 + 2 + 16 + 2 + 2 + 4 + 4 + 4 + 4 + 2 + 2; // 86

fn try_decompress(data: &[u8]) -> Result<Vec<u8>, ()> {
    // bzip2 first (most .aar files), then zlib, then plain
    for decompress in [
        |d: &[u8]| {
            let mut out = Vec::new();
            bzip2::read::BzDecoder::new(d).read_to_end(&mut out).map(|_| out).map_err(|_| ())
        },
        |d: &[u8]| {
            let mut out = Vec::new();
            flate2::read::ZlibDecoder::new(d).read_to_end(&mut out).map(|_| out).map_err(|_| ())
        },
        |d: &[u8]| Ok(d.to_vec()),
    ] {
        if let Ok(out) = decompress(data) {
            return Ok(out);
        }
    }
    Err(())
}

#[derive(Debug, Clone, Default)]
pub struct AardMetadata {
    pub title: String,
    pub description: String,
    pub version: String,
    pub copyright: String,
    pub index_language: String,
    pub article_language: String,
}

fn parse_metadata(meta_bytes: &[u8]) -> Option<AardMetadata> {
    let text = String::from_utf8(try_decompress(meta_bytes).ok()?).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let get = |key: &str| {
        value
            .get(key)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };
    Some(AardMetadata {
        title: get("title"),
        description: get("description"),
        version: get("version"),
        copyright: get("copyright"),
        index_language: get("index_language"),
        article_language: get("article_language"),
    })
}

#[derive(Debug)]
struct Entry {
    headword: String,
    folded: String,
    article_offset: u64,
}

/// A loaded Aard2 dictionary.
#[derive(Debug)]
pub struct AardDictionary {
    name: String,
    aar_path: PathBuf,
    metadata: AardMetadata,
    total_volumes: u16,
    file: Mutex<fs::File>,
    /// Entries sorted by folded headword.
    entries: Vec<Entry>,
    lookup: Vec<(String, usize)>,
    info: DictInfo,
}

impl AardDictionary {
    /// Loads the dictionary from its .aar file.
    pub fn load(aar_path: &Path) -> Result<Self, AardError> {
        let mut file = fs::File::open(aar_path)?;
        let file_size = file.metadata()?.len();

        let mut header = [0u8; HEADER_SIZE];
        file.read_exact(&mut header).map_err(|_| AardError::NotAardFile(aar_path.to_path_buf()))?;

        if &header[..4] != b"aard" {
            return Err(AardError::NotAardFile(aar_path.to_path_buf()));
        }
        let version = u16_be(&header[44..46]);
        let _ = version;
        let volume = u16_be(&header[62..64]);
        let total_volumes = u16_be(&header[64..66]);
        let meta_length = u32_be(&header[66..70]) as usize;
        let words_count = u32_be(&header[70..74]) as usize;
        let articles_base = u32_be(&header[74..78]) as u64;
        let index_item_format = &header[78..82];
        let key_length_format = &header[82..84];
        let _article_length_format = &header[84..86]; // validated, not needed at runtime

        let has_64bit_index = index_item_format.starts_with(b">LQ");
        if !has_64bit_index && !index_item_format.starts_with(b">LL") {
            return Err(AardError::UnsupportedIndexFormat);
        }
        if key_length_format != b">H" || _article_length_format != b">L" {
            return Err(AardError::UnsupportedIndexFormat);
        }
        if file_size < HEADER_SIZE as u64 + meta_length as u64 {
            return Err(AardError::NotAardFile(aar_path.to_path_buf()));
        }

        // Metadata
        let mut meta_bytes = vec![0u8; meta_length];
        file.read_exact(&mut meta_bytes)?;
        let metadata = parse_metadata(&meta_bytes).ok_or_else(|| AardError::MetadataMissing(aar_path.to_path_buf()))?;

        let meta_end = HEADER_SIZE as u64 + meta_length as u64;
        let item_size = if has_64bit_index { 12 } else { 8 };
        let words_base = meta_end + words_count as u64 * item_size as u64;

        let index_start = meta_end;
        let mut entries = Vec::with_capacity(words_count);

        for i in 0..words_count {
            let mut element = [0u8; 12];
            file.seek(SeekFrom::Start(index_start + i as u64 * item_size as u64))?;
            file.read_exact(&mut element[..item_size])?;
            let (article_off, word_off) = if has_64bit_index {
                (u64_be(&element[4..12]), u32_be(&element[..4]) as u64)
            } else {
                (u32_be(&element[4..8]) as u64, u32_be(&element[..4]) as u64)
            };
            let word_at = words_base + word_off;
            file.seek(SeekFrom::Start(word_at))?;
            let mut length_bytes = [0u8; 2];
            file.read_exact(&mut length_bytes)?;
            let word_len = u16_be(&length_bytes) as usize;
            if word_len == 0 || word_len > 65535 {
                continue;
            }
            let mut word_bytes = vec![0u8; word_len];
            file.read_exact(&mut word_bytes)?;
            let headword = String::from_utf8_lossy(&word_bytes).into_owned();
            entries.push(Entry {
                folded: folding::apply(&headword, false),
                headword,
                article_offset: articles_base + article_off,
            });
        }

        entries.sort_by(|a, b| a.folded.cmp(&b.folded));
        let lookup: Vec<(String, usize)> = index_cache::load(aar_path).unwrap_or_else(|| {
            let l: Vec<(String, usize)> = entries.iter().enumerate().map(|(i, e)| (e.folded.clone(), i)).collect();
            index_cache::save(aar_path, &l);
            l
        });

        let stem = aar_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Aard dictionary");
        let mut name = if metadata.title.is_empty() {
            stem.to_string()
        } else {
            let title = metadata.title.clone();
            // Match GoldenDict: Wikipedia/Wikiquote/Wiktionary get the language suffix
            if matches!(title.as_str(), "Wikipedia" | "Wikiquote" | "Wiktionary")
                && !metadata.article_language.is_empty()
            {
                let mut capitalized = metadata.article_language.clone();
                if let Some(first) = capitalized.get_mut(0..1) {
                    first.make_ascii_uppercase();
                }
                format!("{title} ({capitalized})")
            } else {
                title
            }
        };
        if total_volumes > 1 {
            name.push_str(&format!(" ({volume}/{total_volumes})"));
        }

        let info = DictInfo { id: name.clone(), name: name.clone(), description: metadata.description.clone(), word_count: entries.len(), ..Default::default() };
        Ok(Self {
            name,
            aar_path: aar_path.to_path_buf(),
            metadata,
            total_volumes,
            file: Mutex::new(file),
            entries,
            lookup,
            info,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn aar_path(&self) -> &Path {
        &self.aar_path
    }

    pub fn metadata(&self) -> &AardMetadata {
        &self.metadata
    }

    pub fn total_volumes(&self) -> u16 {
        self.total_volumes
    }

    pub fn word_count(&self) -> usize {
        self.entries.len()
    }

    /// Headwords whose folded form starts with `prefix_folded`, up to `max`.
    pub fn search_prefix(&self, prefix_folded: &str, max: usize) -> Vec<String> {
        let start = self.lookup.partition_point(|(w, _)| w.as_str() < prefix_folded);
        let mut out: Vec<String> = Vec::new();
        for &(ref w, idx) in &self.lookup[start..] {
            if !w.starts_with(prefix_folded) || out.len() >= max {
                break;
            }
            let headword = &self.entries[idx].headword;
            if !out.iter().any(|h| h == headword) {
                out.push(headword.clone());
            }
        }
        out
    }

    /// Exact (folded) match; returns entry indices.
    pub fn lookup_exact(&self, query: &str) -> Vec<usize> {
        let folded = folding::apply(query, false);
        let start = self.lookup.partition_point(|(w, _)| w.as_str() < folded.as_str());
        let mut out = Vec::new();
        for &(ref w, idx) in &self.lookup[start..] {
            if w != &folded {
                break;
            }
            if !out.contains(&idx) {
                out.push(idx);
            }
        }
        out
    }

    /// Reads and decodes the article at `index`.
    pub fn article(&self, index: usize) -> String {
        let Some(entry) = self.entries.get(index) else {
            return String::new();
        };
        let offset = entry.article_offset;

        let mut file = match self.file.lock() {
            Ok(file) => file,
            Err(_) => return error_article("article read error (lock poisoned)"),
        };
        if file.seek(SeekFrom::Start(offset)).is_err() {
            return error_article("article seek error");
        }
        let mut size_bytes = [0u8; 4];
        if file.read_exact(&mut size_bytes).is_err() {
            return error_article("article read error");
        }
        let article_size = u32_be(&size_bytes) as usize;
        if article_size > 1024 * 1024 {
            return error_article("article too large");
        }
        let mut body = vec![0u8; article_size];
        if file.read_exact(&mut body).is_err() {
            return error_article("article read error");
        }
        drop(file);

        // Article body: bzip2 or zlib or plain, content is JSON
        let text = match try_decompress(&body) {
            Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
            Err(()) => return error_article("article decompression error"),
        };

        let html = match serde_json::from_str::<serde_json::Value>(&text) {
            Ok(serde_json::Value::Array(items)) => items
                .first()
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| text.clone()),
            Ok(serde_json::Value::Object(map)) => map
                .get("r")
                .and_then(|v| v.as_str())
                .map(|link| {
                    let escaped = escape_json_link(link);
                    format!("<a href=\"{escaped}\">{link}</a>")
                })
                .unwrap_or(text),
            _ => text,
        };

        format!("<div class=\"aard\">{}</div>", convert(&html))
    }
}

fn error_article(message: &str) -> String {
    format!("<div class=\"aard\"><b>{}</b></div>", htmlescape::escape(message))
}

/// Percent-encodes everything except unreserved characters (RFC 3986).
fn escape_json_link(link: &str) -> String {
    let mut out = String::with_capacity(link.len() * 2);
    for byte in link.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b':' | b'/' => {
                out.push(byte as char)
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{byte:02X}"));
            }
        }
    }
    out
}

fn link_regex() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r#"(?s)<a\s+href\s*=\s*"(?:w:|s:)?([^#"]+)""#).unwrap())
}

fn link_regex_single_quote() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r#"(?s)<a\s+href\s*=\s*'(?:w:|s:)?([^#']+)'"#).unwrap())
}

fn anchor_regex() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r#"<a\s+href="bword:([^#"]+)#([^"]+)"#).unwrap())
}

fn self_closing_div_regex() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| {
        regex::Regex::new(r"(<div\s[^>]*)/>").unwrap()
    })
}

/// Converts Aard article text to HTML (EOL handling + link normalization),
/// ported from `convert()` in `aard.cc`.
fn convert(input: &str) -> String {
    let mut in_converted = String::with_capacity(input.len() + 16);
    let mut after_eol = false;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => {
                    in_converted.push_str("<br/>");
                    after_eol = true;
                    continue;
                }
                Some('r') => continue,
                Some(other) => {
                    in_converted.push('\\');
                    in_converted.push(other);
                    after_eol = false;
                }
                None => in_converted.push('\\'),
            }
            continue;
        }
        if c == ' ' && after_eol {
            in_converted.push_str("&nbsp;");
            continue;
        }
        after_eol = false;
        in_converted.push(c);
    }

    let mut text = in_converted;
    text = link_regex().replace_all(&text, r#"<a href="bword:$1""#).into_owned();
    text = link_regex_single_quote().replace_all(&text, r#"<a href="bword:$1""#).into_owned();
    text = anchor_regex().replace_all(&text, r#"<a href="gdlookup://localhost/$1?gdanchor=$2""#).into_owned();
    text = self_closing_div_regex().replace_all(&text, "$1></div>").into_owned();
    text
}

impl Dictionary for AardDictionary {
    fn info(&self) -> DictInfo {
        self.info.clone()
    }
    fn lookup(&self, q: &Query, cancel: &dyn Cancel) -> DictResult<Vec<Hit>> {
        if cancel.is_cancelled() {
            return Err(DictError::Cancelled);
        }
        let hits = match q.mode {
            LookupMode::Prefix => self
                .search_prefix(&q.folded, q.max)
                .into_iter()
                .flat_map(|hw| {
                    self.lookup_exact(&hw)
                        .into_iter()
                        .map(move |idx| Hit { headword: hw.clone(), entry: EntryId(idx as u64) })
                })
                .collect(),
            LookupMode::Exact => self
                .lookup_exact(&q.text)
                .into_iter()
                .map(|idx| Hit { headword: q.text.clone(), entry: EntryId(idx as u64) })
                .collect(),
        };
        Ok(hits)
    }
    fn article(&self, id: EntryId) -> DictResult<Article> {
        Ok(Article { html: AardDictionary::article(self, id.0 as usize), css: None, kind: ArticleKind::Html })
    }
    fn resource(&self, _name: &str) -> DictResult<Option<Bytes>> {
        Ok(None)
    }
}
