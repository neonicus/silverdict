//! Dictd dictionary format support (.index + .dict / .dict.dz),
//! ported from `dictdfiles.cc`. Like the StarDict port this keeps the
//! decoded index in memory and binary-searches it.
//!
//! .index line format: `word\t<base64 offset>\t<base64 size>[\t<original>]`
//! where offset/size refer to the *decompressed* .dict stream, and the
//! base64 is digit-by-digit arithmetic (not RFC 4648 padding rules).

use crate::folding;
use crate::htmlescape;
use crate::index_cache;
use crate::{Article, ArticleKind, Bytes, Cancel, DictError, DictInfo, DictResult, Dictionary, EntryId, Hit, LookupMode, Query};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

#[derive(Debug)]
pub enum DictdError {
    NotIndexFile(PathBuf),
    BadIndexLine { file: PathBuf, line: String },
    MissingCompanion { index: PathBuf, what: &'static str },
    Corrupt(String),
    Io(std::io::Error),
}

impl fmt::Display for DictdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DictdError::NotIndexFile(p) => write!(f, "not a Dictd .index file: {}", p.display()),
            DictdError::BadIndexLine { file, line } => {
                write!(f, "malformed line in {}: {line}", file.display())
            }
            DictdError::MissingCompanion { index, what } => {
                write!(f, "no corresponding .{what} file found for {}", index.display())
            }
            DictdError::Corrupt(msg) => write!(f, "corrupt dictionary data: {msg}"),
            DictdError::Io(e) => write!(f, "i/o error: {e}"),
        }
    }
}

impl std::error::Error for DictdError {}

impl From<std::io::Error> for DictdError {
    fn from(e: std::io::Error) -> Self {
        DictdError::Io(e)
    }
}

/// Dictd's own base64: `number = number * 64 + digit`, no padding.
fn decode_base64(input: &str) -> Result<u64, DictdError> {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut number: u64 = 0;
    for &byte in input.as_bytes() {
        let pos = DIGITS.iter().position(|&d| d == byte);
        let digit = pos.ok_or_else(|| DictdError::Corrupt(format!("invalid base64 character: {byte}")))?;
        number = number
            .checked_mul(64)
            .and_then(|n| n.checked_add(digit as u64))
            .ok_or_else(|| DictdError::Corrupt(format!("base64 value too large: {input}")))?;
    }
    Ok(number)
}

fn read_dict_data(path: &Path) -> Result<Vec<u8>, DictdError> {
    index_cache::read_maybe_compressed_cached(path).map_err(|e| {
        DictdError::Corrupt(format!("cannot read {}: {e}", path.display()))
    })
}

/// Backing store for the .dict body: mmap for plain files, Vec for `.dz`.
#[derive(Debug)]
enum DictBody {
    Mapped(memmap2::Mmap),
    Owned(Vec<u8>),
}

impl DictBody {
    fn as_slice(&self) -> &[u8] {
        match self {
            DictBody::Mapped(m) => m,
            DictBody::Owned(v) => v,
        }
    }
}

fn load_dict_body(path: &Path) -> Result<DictBody, DictdError> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext == "dz" || ext == "gz" {
        return Ok(DictBody::Owned(read_dict_data(path)?));
    }
    let file = fs::File::open(path)?;
    // SAFETY: read-only mapping of immutable dictionary data.
    let map = unsafe { memmap2::Mmap::map(&file) }
        .map_err(|e| DictdError::Corrupt(format!("cannot map {}: {e}", path.display())))?;
    Ok(DictBody::Mapped(map))
}

#[derive(Debug)]
struct Entry {
    headword: String,
    offset: u32,
    size: u32,
}

/// A loaded Dictd dictionary.
#[derive(Debug)]
pub struct DictdDictionary {
    name: String,
    index_path: PathBuf,
    dict_data: DictBody,
    entries: Vec<Entry>,
    /// (folded word, index into `entries`), sorted — includes 4th-column original-case keys.
    lookup: Vec<(String, usize)>,
    info: DictInfo,
}

impl DictdDictionary {
    /// Loads the dictionary from its .index file.
    pub fn load(index_path: &Path) -> Result<Self, DictdError> {
        if index_path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("index"))
            != Some(true)
        {
            return Err(DictdError::NotIndexFile(index_path.to_path_buf()));
        }

        let stem = index_path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| DictdError::Corrupt("bad .index filename".into()))?;
        let dir = index_path.parent().unwrap_or_else(|| Path::new("."));

        let dict_path = ["dict", "dict.dz"]
            .iter()
            .map(|ext| dir.join(format!("{stem}.{ext}")))
            .find(|p| p.is_file())
            .ok_or_else(|| DictdError::MissingCompanion {
                index: index_path.to_path_buf(),
                what: "dict",
            })?;

        let raw = fs::read_to_string(index_path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::InvalidData {
                DictdError::NotIndexFile(index_path.to_path_buf())
            } else {
                DictdError::Io(e)
            }
        })?;

        let mut entries = Vec::new();
        let mut name_hint = None;

        for line in raw.lines() {
            let line = line.strip_suffix('\r').unwrap_or(line);
            if line.is_empty() {
                continue;
            }
            let mut tabs = line.split('\t');
            let word = match tabs.next() {
                Some(w) if !w.is_empty() => w,
                _ => continue,
            };
            let (Some(offset_b64), Some(size_b64)) = (tabs.next(), tabs.next()) else {
                continue;
            };
            let original = tabs.next().map(str::to_string);
            if tabs.next().is_some() {
                continue; // too many columns; skip as the C++ does
            }
            let offset = decode_base64(offset_b64)? as u32;
            let size = decode_base64(size_b64)? as u32;

            // Dictionary name via the 00databaseshort pseudo-entry
            if (word.starts_with("00databaseshort") || word.starts_with("00-database-short"))
                && name_hint.is_none()
            {
                let body = read_dict_data(&dict_path).ok().and_then(|data| {
                    data.get(offset as usize..(offset as usize).saturating_add(size as usize))
                        .map(|slice| slice.to_vec())
                });
                name_hint = body.as_deref().and_then(parse_name_from_body);
            }

            entries.push(Entry { headword: word.to_string(), offset, size });
            if let Some(original) = original {
                if original != word {
                    entries.push(Entry { headword: original.clone(), offset, size });
                }
            }
        }

        entries.sort_by_cached_key(|e| folding::apply(&e.headword, false));
        let lookup: Vec<(String, usize)> = index_cache::load(&index_path).unwrap_or_else(|| {
            let l: Vec<(String, usize)> = entries
                .iter()
                .enumerate()
                .map(|(i, e)| (folding::apply(&e.headword, false), i))
                .collect();
            index_cache::save(&index_path, &l);
            l
        });

        let dict_data = load_dict_body(&dict_path)?;

        let name = name_hint.unwrap_or_else(|| stem.to_string());

        let info = DictInfo { id: name.clone(), name: name.clone(), word_count: entries.len(), ..Default::default() };
        Ok(Self { name, index_path: index_path.to_path_buf(), dict_data, entries, lookup, info })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn index_path(&self) -> &Path {
        &self.index_path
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

    /// Renders the article for entry `index` as an HTML fragment.
    pub fn article(&self, index: usize) -> String {
        let Some(entry) = self.entries.get(index) else {
            return String::new();
        };
        let start = entry.offset as usize;
        let end = start.saturating_add(entry.size as usize);
        let Some(body) = self.dict_data.as_slice().get(start..end) else {
            return format!(
                "<div class=\"dictd_article\"><b>Incorrect offset in .dict (entry {})</b></div>",
                htmlescape::escape(&entry.headword)
            );
        };
        render_article(body)
    }
}

fn parse_name_from_body(body: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(body).into_owned();
    let after_headword = if text.starts_with("00databaseshort") || text.starts_with("00-database-short") {
        text.split_once('\n').map(|(_, rest)| rest)?
    } else {
        text.as_str()
    };
    let first_line = after_headword.lines().next()?.trim();
    if first_line.is_empty() {
        None
    } else {
        Some(first_line.to_string())
    }
}

fn phonetic_regex() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"\\([^\\]+)\\").unwrap())
}

fn refs_regex() -> &'static regex::Regex {
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"\{([^{}]+)\}").unwrap())
}

fn render_article(body: &[u8]) -> String {
    let text = String::from_utf8_lossy(body);
    let preformatted = htmlescape::preformat(&text, false);
    let with_phonetics = phonetic_regex()
        .replace_all(&preformatted, r#"<span class="dictd_phonetic">$1</span>"#)
        .into_owned();
    let with_links = refs_regex()
        .replace_all(&with_phonetics, r#"<a href="gdlookup://localhost/$1">$1</a>"#)
        .into_owned();
    format!("<div class=\"dictd_article\">{with_links}</div>")
}

impl Dictionary for DictdDictionary {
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
        Ok(Article { html: DictdDictionary::article(self, id.0 as usize), css: None, kind: ArticleKind::Html })
    }
    fn resource(&self, name: &str) -> DictResult<Option<Bytes>> {
        Ok(crate::resource::dictd_resource(self.index_path(), name).map(|v| Arc::<[u8]>::from(v)))
    }
}
