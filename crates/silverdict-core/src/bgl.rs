//! Babylon `.bgl` dictionary support, ported from `bgl_babylon.cc` +
//! the reader paths of `bgl.cc`.
//!
//! A `.bgl` file is a 6-byte header (magic `12 34 00`, format byte, then
//! a 16-bit offset to the gzip stream) followed by one gzip-compressed
//! stream of typed blocks. Unlike GoldenDict — which first builds a
//! separate btree index file — this port decompresses the whole stream
//! once and keeps every entry in memory, matching the StarDict/Dictd
//! readers in this crate.

use crate::folding;
use crate::htmlescape;
use crate::index_cache;
use crate::{Article, ArticleKind, Bytes, Cancel, DictError, DictInfo, DictResult, Dictionary, EntryId, Hit, LookupMode, Query};
use encoding_rs::Encoding;
use flate2::read::GzDecoder;
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug)]
pub enum BglError {
    NotBglFile(PathBuf),
    Decompress(String),
    Io(std::io::Error),
}

impl fmt::Display for BglError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BglError::NotBglFile(p) => write!(f, "not a Babylon .bgl file: {}", p.display()),
            BglError::Decompress(e) => write!(f, "cannot decompress .bgl stream: {e}"),
            BglError::Io(e) => write!(f, "i/o error: {e}"),
        }
    }
}

impl std::error::Error for BglError {}

impl From<std::io::Error> for BglError {
    fn from(e: std::io::Error) -> Self {
        BglError::Io(e)
    }
}

/// Babylon charsets indexed by the block's charset code (bgl_charset table).
const BGL_CHARSET: [&str; 14] = [
    "WINDOWS-1252", // Default
    "WINDOWS-1252", // Latin
    "WINDOWS-1250", // Eastern European
    "WINDOWS-1251", // Cyrillic
    "CP932",        // Japanese
    "BIG5",         // Traditional Chinese
    "GB18030",      // Simplified Chinese
    "CP1257",       // Baltic
    "CP1253",       // Greek
    "EUC-KR",       // Korean
    "ISO-8859-9",   // Turkish
    "WINDOWS-1255", // Hebrew
    "CP1256",       // Arabic
    "CP874",        // Thai
];

/// Part-of-speech labels referenced by the 0x14 0x02 <code> marker.
const PART_OF_SPEECH: [&str; 11] = [
    "n.", "adj.", "v.", "adv.", "interj.", "pron.", "prep.", "conj.", "suff.", "pref.", "art.",
];

/// Prefix inserted at a 0x1E resource-reference marker. The GUI resolves
/// `bres://<filename>` through `Dictionary::resource`.
const RESOURCE_PREFIX: &str = "bres://";

/// Maps a Babylon charset name to an `encoding_rs` codec.
fn encoding_for(name: &str) -> &'static Encoding {
    use encoding_rs::*;
    match name.trim().to_ascii_uppercase().as_str() {
        "WINDOWS-1252" | "CP1252" | "LATIN" | "DEFAULT" | "LATIN1" => WINDOWS_1252,
        "WINDOWS-1250" | "CP1250" => WINDOWS_1250,
        "WINDOWS-1251" | "CP1251" => WINDOWS_1251,
        "CP932" | "SHIFT_JIS" | "SHIFT-JIS" | "SJIS" => SHIFT_JIS,
        "BIG5" => BIG5,
        "GB18030" | "GBK" | "GB2312" => GB18030,
        "CP1257" | "WINDOWS-1257" => WINDOWS_1257,
        "CP1253" | "WINDOWS-1253" => WINDOWS_1253,
        "EUC-KR" | "EUCKR" => EUC_KR,
        "ISO-8859-9" | "CP1254" | "WINDOWS-1254" => WINDOWS_1254,
        "WINDOWS-1255" | "CP1255" => WINDOWS_1255,
        "CP1256" | "WINDOWS-1256" => WINDOWS_1256,
        "CP874" | "WINDOWS-874" => WINDOWS_874,
        _ => UTF_8,
    }
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
enum Field {
    Default,
    Source,
    Target,
}

/// Character-set context used while decoding one article.
struct CharsetCtx {
    default: String,
    source: String,
    target: String,
}

impl CharsetCtx {
    fn charset_for(&self, field: Field) -> &str {
        match field {
            Field::Default => {
                if !self.default.is_empty() {
                    &self.default
                } else {
                    &self.source
                }
            }
            Field::Source => {
                if !self.source.is_empty() {
                    &self.source
                } else {
                    &self.default
                }
            }
            Field::Target => {
                if !self.target.is_empty() {
                    &self.target
                } else {
                    &self.default
                }
            }
        }
    }

    /// Converts one field to a UTF-8 `String` (mirrors `convertToUtf8`).
    fn to_utf8(&self, bytes: &[u8], field: Field) -> String {
        if bytes.starts_with(b"<charset c=U>") {
            return String::from_utf8_lossy(bytes).into_owned();
        }
        let name = self.charset_for(field);
        if name.is_empty() || name.eq_ignore_ascii_case("UTF-8") {
            return String::from_utf8_lossy(bytes).into_owned();
        }
        let (cow, _, _) = encoding_for(name).decode(bytes);
        cow.into_owned()
    }
}

fn be_u16(s: &[u8]) -> u16 {
    u16::from_be_bytes([s[0], s[1]])
}

fn be_u32(s: &[u8]) -> u32 {
    u32::from_be_bytes([s[0], s[1], s[2], s[3]])
}

/// One decoded block from the gzip stream.
struct Block {
    kind: u8,
    data: Vec<u8>,
}

/// Sequential reader over the decompressed block stream.
struct BlockReader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> BlockReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// Reads `bytes` big-endian bytes into a u32 (`bgl_readnum`).
    fn read_num(&mut self, bytes: usize) -> Option<u32> {
        if bytes < 1 || bytes > 4 || self.pos + bytes > self.data.len() {
            return None;
        }
        let mut val = 0u32;
        for _ in 0..bytes {
            val = (val << 8) | self.data[self.pos] as u32;
            self.pos += 1;
        }
        Some(val)
    }

    /// Reads the next block; `None` at end of stream or on error.
    fn next_block(&mut self) -> Option<Block> {
        if self.pos >= self.data.len() {
            return None;
        }
        let first = self.read_num(1)?;
        let kind = (first & 0x0f) as u8;
        if kind == 4 {
            return None; // explicit end-of-file marker
        }
        let hi = (first >> 4) as usize;
        let length = if hi < 4 {
            self.read_num(hi + 1)? as usize
        } else {
            hi - 4
        };
        if length == 0 {
            return Some(Block { kind, data: Vec::new() });
        }
        if self.pos + length > self.data.len() {
            return None;
        }
        let data = self.data[self.pos..self.pos + length].to_vec();
        self.pos += length;
        Some(Block { kind, data })
    }
}

/// Recovered metadata from the header blocks.
#[derive(Default)]
struct Meta {
    title: String,
    author: String,
    email: String,
    copyright: String,
    description: String,
    source_lang: u8,
    target_lang: u8,
    default_charset: String,
    source_charset: String,
    target_charset: String,
    is_utf8: bool,
}

fn charset_from_code(code: u8) -> Option<&'static str> {
    let mut idx = code as usize;
    if code > 64 {
        idx = code as usize - 65;
    }
    if idx >= 14 {
        idx = 0;
    }
    BGL_CHARSET.get(idx).copied()
}

/// First pass: reads title/author/langs/charsets/icon-ish metadata.
fn read_meta(decompressed: &[u8]) -> Meta {
    let mut meta = Meta::default();
    let mut reader = BlockReader::new(decompressed);
    while let Some(block) = reader.next_block() {
        match block.kind {
            0 => {
                // Charset declaration: data = [8, ?, charsetCode].
                if block.data.len() >= 3 && block.data[0] == 8 {
                    if let Some(name) = charset_from_code(block.data[2]) {
                        meta.default_charset = name.to_string();
                    }
                }
            }
            3 => {
                if block.data.len() < 2 {
                    continue;
                }
                match block.data[1] {
                    1 => meta.title = String::from_utf8_lossy(&block.data[2..]).into_owned(),
                    2 => meta.author = String::from_utf8_lossy(&block.data[2..]).into_owned(),
                    3 => meta.email = String::from_utf8_lossy(&block.data[2..]).into_owned(),
                    4 => meta.copyright = String::from_utf8_lossy(&block.data[2..]).into_owned(),
                    7 => {
                        if block.data.len() > 5 {
                            meta.source_lang = block.data[5];
                        }
                    }
                    8 => {
                        if block.data.len() > 5 {
                            meta.target_lang = block.data[5];
                        }
                    }
                    9 => {
                        let mut desc = String::new();
                        for &b in &block.data[2..] {
                            match b {
                                b'\r' => {}
                                b'\n' => desc.push_str("<br>"),
                                _ => desc.push(b as char),
                            }
                        }
                        meta.description = desc;
                    }
                    17 => {
                        if block.data.len() >= 5 && (block.data[4] & 0x80) != 0 {
                            meta.is_utf8 = true;
                        }
                    }
                    26 => {
                        if let Some(name) = block.data.get(2).and_then(|c| charset_from_code(*c)) {
                            if meta.source_charset.is_empty() {
                                meta.source_charset = name.to_string();
                            }
                        }
                    }
                    27 => {
                        if let Some(name) = block.data.get(2).and_then(|c| charset_from_code(*c)) {
                            if meta.target_charset.is_empty() {
                                meta.target_charset = name.to_string();
                            }
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    if meta.is_utf8 {
        meta.default_charset = "UTF-8".to_string();
        meta.source_charset = "UTF-8".to_string();
        meta.target_charset = "UTF-8".to_string();
    }

    // Metadata strings are stored in the target charset.
    let ctx = CharsetCtx {
        default: meta.default_charset.clone(),
        source: meta.source_charset.clone(),
        target: meta.target_charset.clone(),
    };
    meta.title = ctx.to_utf8(meta.title.as_bytes(), Field::Target);
    meta.author = ctx.to_utf8(meta.author.as_bytes(), Field::Target);
    meta.email = ctx.to_utf8(meta.email.as_bytes(), Field::Target);
    meta.copyright = ctx.to_utf8(meta.copyright.as_bytes(), Field::Target);
    meta.description = ctx.to_utf8(meta.description.as_bytes(), Field::Target);
    meta
}

/// A single decoded entry.
#[derive(Debug)]
struct Entry {
    headword: String,
    displayed: String,
    /// Fully converted article HTML (already in UTF-8).
    definition: String,
}

/// A loaded Babylon dictionary.
#[derive(Debug)]
pub struct BglDictionary {
    pub path: PathBuf,
    name: String,
    entries: Vec<Entry>,
    /// (folded key -> entry index), sorted by key.
    lookup: Vec<(String, usize)>,
    /// Embedded resources keyed by lowercase filename.
    resources: HashMap<String, Vec<u8>>,
    info: DictInfo,
}

impl BglDictionary {
    /// Loads a `.bgl` file.
    pub fn load(path: &Path) -> Result<Self, BglError> {
        let raw = fs::read(path)?;
        if raw.len() < 6 || &raw[0..3] != b"\x12\x34\x00" || raw[3] == 0 || raw[3] > 2 {
            return Err(BglError::NotBglFile(path.to_path_buf()));
        }
        let gz_off = ((raw[4] as usize) << 8) | raw[5] as usize;
        if gz_off < 6 || gz_off > raw.len() {
            return Err(BglError::NotBglFile(path.to_path_buf()));
        }

        let decompressed = if let Some(cached) = index_cache::load_blob(path) {
            cached
        } else {
            let mut out = Vec::new();
            GzDecoder::new(&raw[gz_off..])
                .read_to_end(&mut out)
                .map_err(|e| BglError::Decompress(e.to_string()))?;
            index_cache::save_blob(path, &out);
            out
        };

        let meta = read_meta(&decompressed);
        let ctx = CharsetCtx {
            default: meta.default_charset.clone(),
            source: meta.source_charset.clone(),
            target: meta.target_charset.clone(),
        };

        let mut parsed: Vec<ParsedEntry> = Vec::new();
        let mut resources: HashMap<String, Vec<u8>> = HashMap::new();
        let mut reader = BlockReader::new(&decompressed);
        while let Some(block) = reader.next_block() {
            match block.kind {
                2 => {
                    // Embedded resource: [len][filename][data...].
                    if block.data.is_empty() {
                        continue;
                    }
                    let name_len = block.data[0] as usize;
                    if 1 + name_len > block.data.len() {
                        continue;
                    }
                    let name =
                        String::from_utf8_lossy(&block.data[1..1 + name_len]).into_owned();
                    let body = block.data[1 + name_len..].to_vec();
                    resources.insert(name.to_ascii_lowercase(), body);
                }
                1 | 7 | 10 | 11 => {
                    if let Some(entry) = parse_entry(block.kind, &block.data, &ctx) {
                        parsed.push(entry);
                    }
                }
                _ => {}
            }
        }

        // Build the (folded key -> entry) lookup, indexing headword + alternates.
        let lookup = index_cache::load(path).unwrap_or_else(|| {
            let mut l: Vec<(String, usize)> = Vec::new();
            for (idx, pe) in parsed.iter().enumerate() {
                let mut candidates: Vec<&str> = vec![pe.entry.headword.as_str()];
                candidates.extend(pe.alternates.iter().map(|s| s.as_str()));
                for cand in candidates {
                    if let Some(key) = index_key(cand) {
                        l.push((key, idx));
                    }
                }
            }
            l.sort_by(|a, b| a.0.cmp(&b.0));
            index_cache::save(path, &l);
            l
        });

        let entries: Vec<Entry> = parsed.into_iter().map(|pe| pe.entry).collect();

        let name = if meta.title.trim().is_empty() {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Babylon dictionary")
                .to_string()
        } else {
            meta.title.clone()
        };

        let info = DictInfo { id: name.clone(), name: name.clone(), description: meta.description.clone(), word_count: entries.len(), ..Default::default() };
        Ok(Self { path: path.to_path_buf(), name, entries, lookup, resources, info })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn word_count(&self) -> usize {
        self.entries.len()
    }

    /// Headwords whose folded form starts with `prefix_folded`, up to `max`.
    pub fn search_prefix(&self, prefix_folded: &str, max: usize) -> Vec<String> {
        let start = self.lookup.partition_point(|(w, _)| w.as_str() < prefix_folded);
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for &(ref w, idx) in &self.lookup[start..] {
            if !w.starts_with(prefix_folded) {
                break;
            }
            let head = display_headword(&self.entries[idx]);
            if seen.insert(head.clone()) {
                out.push(head);
                if out.len() >= max {
                    break;
                }
            }
        }
        out
    }

    /// Exact (folded) match; returns entry indices (may resolve synonyms).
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

    /// Renders the article at `index` as an HTML fragment.
    pub fn article(&self, index: usize) -> String {
        let Some(entry) = self.entries.get(index) else {
            return String::new();
        };
        let head = display_headword(entry);
        format!("<h3>{head}</h3><div class=\"bgl\">{}</div>", entry.definition)
    }

    /// Looks up an embedded resource (image/audio) by filename.
    pub fn resource(&self, name: &str) -> Option<Vec<u8>> {
        let key = name.to_ascii_lowercase();
        if let Some(data) = self.resources.get(&key) {
            return Some(data.clone());
        }
        let base = key.rsplit('/').next().unwrap_or(&key);
        self.resources.get(base).cloned()
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// The displayed headword (falls back to the headword) with `$n$` → `<sup>n</sup>`.
fn display_headword(entry: &Entry) -> String {
    let raw = if entry.displayed.trim().is_empty() {
        &entry.headword
    } else {
        &entry.displayed
    };
    postfix_to_superscript(raw)
}

/// Converts a `$1$`-style postfix to `<sup>1</sup>` (`postfixToSuperscript`).
fn postfix_to_superscript(input: &str) -> String {
    let bytes = input.as_bytes();
    if bytes.is_empty() || *bytes.last().unwrap() != b'$' {
        return input.to_string();
    }
    let n = bytes.len();
    let mut x = n as isize - 2;
    while x >= 0 {
        let c = bytes[x as usize];
        if c == b'$' {
            let xi = x as usize;
            if n - xi - 2 > 2 {
                return input[..xi].to_string();
            }
            return format!("{}<sup>{}</sup>", &input[..xi], &input[xi + 1..n - 1]);
        } else if !c.is_ascii_digit() {
            break;
        }
        x -= 1;
    }
    input.to_string()
}

/// Removes a `$1$`-style postfix (`removePostfix`).
fn remove_postfix(input: &str) -> String {
    let bytes = input.as_bytes();
    if bytes.last() == Some(&b'$') {
        let n = bytes.len();
        let mut x = n as isize - 2;
        while x >= 0 {
            let c = bytes[x as usize];
            if c == b'$' {
                return input[..x as usize].to_string();
            } else if !c.is_ascii_digit() {
                break;
            }
            x -= 1;
        }
    }
    input.to_string()
}

/// Computes the folded index key for a headword/alternate (`addEntryToIndex`).
fn index_key(word: &str) -> Option<String> {
    let w = word.trim();
    if w.is_empty() || w.starts_with('/') {
        return None;
    }
    let w = if w.ends_with('$') { remove_postfix(w) } else { w.to_string() };
    let w = w.trim();
    if w.is_empty() {
        return None;
    }
    Some(folding::apply(w, false))
}

/// Parses one entry block (type 1/7/10/11).
fn parse_entry(kind: u8, data: &[u8], ctx: &CharsetCtx) -> Option<ParsedEntry> {
    let mut pos = 0usize;

    let headword_len: usize;
    if kind == 11 {
        pos = 1;
        if pos + 4 > data.len() {
            return None;
        }
        headword_len = be_u32(&data[pos..]) as usize;
        pos += 4;
    } else {
        if pos + 1 > data.len() {
            return None;
        }
        headword_len = data[pos] as usize;
        pos += 1;
    }
    if pos + headword_len > data.len() {
        return None;
    }
    let mut headword = ctx.to_utf8(&data[pos..pos + headword_len], Field::Source);
    pos += headword_len;
    if headword.contains("&#") {
        headword = htmlescape::decode_entities(&headword);
    }

    let mut alternates: Vec<String> = Vec::new();

    if kind == 11 {
        if pos + 4 > data.len() {
            return None;
        }
        let alts_num = be_u32(&data[pos..]) as usize;
        pos += 4;
        for _ in 0..alts_num {
            if pos + 4 > data.len() {
                break;
            }
            let alen = be_u32(&data[pos..]) as usize;
            pos += 4;
            if pos + alen > data.len() {
                break;
            }
            let mut alt = ctx.to_utf8(&data[pos..pos + alen], Field::Source);
            pos += alen;
            if alt.contains("&#") {
                alt = htmlescape::decode_entities(&alt);
            }
            alternates.push(alt);
        }
    }

    // Definition length.
    let def_len: usize;
    if kind == 11 {
        if pos + 4 > data.len() {
            return None;
        }
        def_len = be_u32(&data[pos..]) as usize;
        pos += 4;
    } else {
        if pos + 2 > data.len() {
            return None;
        }
        def_len = be_u16(&data[pos..]) as usize;
        pos += 2;
    }
    if pos + def_len > data.len() {
        return None;
    }
    let (def_raw, displayed_raw, transcription) = parse_definition(&data[pos..pos + def_len], ctx);
    pos += def_len;

    let mut definition = ctx.to_utf8(&def_raw, Field::Target);
    if !transcription.is_empty() {
        definition = format!("<span class=\"bgltrn\">{transcription}</span>{definition}");
    }
    let displayed = if displayed_raw.is_empty() {
        String::new()
    } else {
        ctx.to_utf8(&displayed_raw, Field::Target)
    };

    // Trailing alternate forms.
    while pos < data.len() {
        let alen = data[pos] as usize;
        pos += 1;
        if pos + alen > data.len() {
            break;
        }
        let mut alt = ctx.to_utf8(&data[pos..pos + alen], Field::Source);
        pos += alen;
        if alt.contains("&#") {
            alt = htmlescape::decode_entities(&alt);
        }
        alternates.push(alt);
    }

    // Add the displayed headword as an alternate when the headword looks like
    // an identifier (two or more digits in it).
    if headword != displayed {
        let total_digits = headword.chars().filter(|c| c.is_ascii_digit()).count();
        if total_digits > 1 {
            if displayed.contains('<') || displayed.contains('&') {
                let unescaped = htmlescape::decode_entities(&displayed);
                if unescaped != headword {
                    alternates.push(unescaped);
                }
            } else {
                alternates.push(displayed.clone());
            }
        }
    }

    // Keep alternates alongside the entry so the lookup builder can index them.
    Some(ParsedEntry { entry: Entry { headword, displayed, definition }, alternates })
}

/// An entry plus its alternate headwords (used only while building the lookup).
struct ParsedEntry {
    entry: Entry,
    alternates: Vec<String>,
}

/// Parses a definition body, returning (raw bytes with inline markup,
/// displayed-headword bytes, transcription string).
fn parse_definition(s: &[u8], ctx: &CharsetCtx) -> (Vec<u8>, Vec<u8>, String) {
    let len = s.len();
    let mut out: Vec<u8> = Vec::with_capacity(len + 16);
    let mut displayed: Vec<u8> = Vec::new();
    let mut transcription = String::new();
    let mut def_body_ended = false;
    let mut i = 0usize;

    while i < len {
        let b = s[i];
        if b == 0x0a {
            out.extend_from_slice(b"<br>");
            i += 1;
        } else if b == 6 {
            i += 2;
            out.push(b' ');
        } else if b >= 0x40 && len - i >= 2 && s[i + 1] == 0x18 {
            // Hidden displayed headword — skip it.
            let length = (b - 0x3f) as usize;
            if length > len - i - 2 {
                break;
            }
            i += length + 2;
        } else if b == 0x18 {
            // Displayed headword.
            if i + 1 >= len {
                break;
            }
            let length = s[i + 1] as usize;
            if length > len - i - 2 || i + 2 + length > len {
                break;
            }
            displayed = s[i + 2..i + 2 + length].to_vec();
            i += length + 2;
        } else if b == 0x28 && def_body_ended && len - i >= 3 {
            // 2-byte-sized displayed headword.
            let length = be_u16(&s[i + 1..]) as usize;
            if length > len - i - 3 || i + 3 + length > len {
                break;
            }
            displayed = s[i + 3..i + 3 + length].to_vec();
            i += length + 3;
        } else if b == 0x50 && len - i >= 3 && s[i + 1] == 0x1b {
            // 1-byte-sized transcription.
            let length = s[i + 2] as usize;
            if length > len - i - 3 || i + 3 + length > len {
                break;
            }
            transcription = decode_transcription(&s[i + 3..i + 3 + length], ctx);
            i += length + 3;
        } else if b == 0x60 && len - i >= 4 && s[i + 1] == 0x1b {
            // 2-byte-sized transcription.
            let length = be_u16(&s[i + 2..]) as usize;
            if length > len - i - 4 || i + 4 + length > len {
                break;
            }
            transcription = decode_transcription(&s[i + 4..i + 4 + length], ctx);
            i += length + 4;
        } else if b >= 0x40 && len - i >= 2 && s[i + 1] == 0x1b {
            // Hidden transcription — skip it.
            let length = (b - 0x3f) as usize;
            if length > len - i - 2 {
                break;
            }
            i += length + 2;
        } else if b == 0x1e {
            // Resource reference begin marker.
            out.extend_from_slice(RESOURCE_PREFIX.as_bytes());
            i += 1;
        } else if b == 0x1f {
            // Resource reference end marker.
            i += 1;
        } else if b < 0x20 {
            if i + 3 <= len && s[i] == 0x14 && s[i + 1] == 0x02 {
                let idx = s[i + 2].wrapping_sub(0x30) as usize;
                if idx <= 10 {
                    let mut prefixed =
                        format!("<span class=\"bglpos\">{}</span> ", PART_OF_SPEECH[idx])
                            .into_bytes();
                    prefixed.extend_from_slice(&out);
                    out = prefixed;
                }
                i += 3;
            } else if s[i] == 0x14 {
                def_body_ended = true;
                i += 1;
            } else if s[i] == 0x1a {
                if i + 1 >= len {
                    break;
                }
                let length = s[i + 1] as usize;
                if length <= 10 {
                    if i + 2 + length > len {
                        break;
                    }
                    let mut root = s[i + 2..i + 2 + length].to_vec();
                    root.reverse();
                    out.extend_from_slice(b" (");
                    out.extend_from_slice(&root);
                    out.push(b')');
                    i += length + 2;
                } else {
                    i += 1;
                }
            } else {
                out.push(s[i]);
                i += 1;
            }
        } else {
            out.push(s[i]);
            i += 1;
        }
    }

    (out, displayed, transcription)
}

/// Decodes a transcription: UTF-8 when the target charset is UTF-8,
/// otherwise CP1252 (`transcription` handling in `readEntry`).
fn decode_transcription(bytes: &[u8], ctx: &CharsetCtx) -> String {
    if ctx.charset_for(Field::Target).eq_ignore_ascii_case("UTF-8") {
        String::from_utf8_lossy(bytes).into_owned()
    } else {
        let (cow, _, _) = encoding_rs::WINDOWS_1252.decode(bytes);
        cow.into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;

    /// Encodes one block the way `BlockReader::next_block` decodes it.
    fn push_block(out: &mut Vec<u8>, kind: u8, data: &[u8]) {
        let len = data.len();
        if len <= 11 {
            out.push(((len as u8 + 4) << 4) | kind);
        } else if len <= 0xffff {
            out.push(0x10 | kind);
            out.extend_from_slice(&(len as u16).to_be_bytes());
        } else {
            out.push(0x20 | kind);
            out.push((len >> 16) as u8);
            out.push((len >> 8) as u8);
            out.push(len as u8);
        }
        out.extend_from_slice(data);
    }

    /// Builds a small UTF-8 Babylon file: header + gzip(blocks).
    fn build_bgl() -> Vec<u8> {
        let mut blocks: Vec<u8> = Vec::new();

        // UTF-8 flag (type 3, sub 17, high bit set on data[4]).
        push_block(&mut blocks, 3, &[0x00, 17, 0x00, 0x00, 0x80]);
        // Title (type 3, sub 1).
        let mut title = vec![0x00, 1];
        title.extend_from_slice(b"My Babylon Test");
        push_block(&mut blocks, 3, &title);

        // Two plain entries (type 1: [hlen][headword][dlen u16][definition]).
        for (head, def) in [("hello", "A greeting."), ("hero", "A brave person.")] {
            let mut body = Vec::new();
            body.push(head.len() as u8);
            body.extend_from_slice(head.as_bytes());
            body.extend_from_slice(&(def.len() as u16).to_be_bytes());
            body.extend_from_slice(def.as_bytes());
            push_block(&mut blocks, 1, &body);
        }

        // One embedded resource (type 2): [namelen][filename][data...].
        let mut res = Vec::new();
        let fname = b"pic.png";
        res.push(fname.len() as u8);
        res.extend_from_slice(fname);
        res.extend_from_slice(b"PNGDATA");
        push_block(&mut blocks, 2, &res);

        // End-of-stream marker.
        blocks.push(0x04);

        let mut gz = GzEncoder::new(Vec::new(), Compression::default());
        gz.write_all(&blocks).unwrap();
        let compressed = gz.finish().unwrap();

        // 6-byte header: magic, format 2, gz offset = 6.
        let mut file = vec![0x12, 0x34, 0x00, 0x02, 0x00, 0x06];
        file.extend_from_slice(&compressed);
        file
    }

    fn write_temp(tag: &str, bytes: &[u8]) -> PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!("silverdict_bgl_test_{}_{}.bgl", tag, std::process::id()));
        fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn loads_metadata_and_entries() {
        let path = write_temp("load", &build_bgl());
        let dict = BglDictionary::load(&path).expect("load");
        assert_eq!(dict.name(), "My Babylon Test");
        assert_eq!(dict.word_count(), 2);

        let hits = dict.lookup_exact("hello");
        assert_eq!(hits.len(), 1);
        let article = dict.article(hits[0]);
        assert!(article.contains("A greeting."), "article: {article}");
        assert!(article.contains("<h3>"));

        // Prefix search.
        let prefix = dict.search_prefix(&folding::apply("her", false), 10);
        assert!(prefix.contains(&"hero".to_string()) || prefix.contains(&"hello".to_string()));

        // Embedded resource lookup is case-insensitive.
        assert_eq!(dict.resource("PIC.PNG").as_deref(), Some(b"PNGDATA".as_slice()));

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn rejects_non_bgl() {
        let path = write_temp("reject", b"not a bgl file at all");
        assert!(matches!(BglDictionary::load(&path), Err(BglError::NotBglFile(_))));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn postfix_and_index_keys() {
        assert_eq!(postfix_to_superscript("word$1$"), "word<sup>1</sup>");
        assert_eq!(postfix_to_superscript("word$123$"), "word");
        assert_eq!(remove_postfix("word$2$"), "word");
        assert_eq!(index_key("/skipme"), None);
        assert!(index_key("Hello").is_some());
    }
}

impl Dictionary for BglDictionary {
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
        Ok(Article { html: BglDictionary::article(self, id.0 as usize), css: None, kind: ArticleKind::Html })
    }
    fn resource(&self, name: &str) -> DictResult<Option<Bytes>> {
        Ok(BglDictionary::resource(self, name).map(|v| Arc::<[u8]>::from(v)))
    }
}
