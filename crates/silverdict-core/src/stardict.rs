//! StarDict dictionary format support (.ifo/.idx/.syn/.dict),
//! ported from `stardict.cc`. Unlike the C++ original — which builds
//! a custom btree index on first use — this port keeps the decoded
//! .idx in memory and binary-searches it, which is equivalent for
//! lookup workloads.

use crate::folding;
use crate::htmlescape;
use crate::index_cache;
use crate::{Article, ArticleKind, Bytes, Cancel, DictError, DictInfo, DictResult, Dictionary, EntryId, Hit, LookupMode, Query};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug)]
pub enum StardictError {
    NotIfoFile(PathBuf),
    BadField { file: PathBuf, line: String },
    MissingCompanion { ifo: PathBuf, what: &'static str },
    Unsupported64BitIndex(PathBuf),
    Corrupt(String),
    Io(std::io::Error),
}

impl fmt::Display for StardictError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StardictError::NotIfoFile(p) => write!(f, "not a StarDict .ifo file: {}", p.display()),
            StardictError::BadField { file, line } => {
                write!(f, "bad field in {}: {line}", file.display())
            }
            StardictError::MissingCompanion { ifo, what } => {
                write!(f, "no corresponding .{what} file found for {}", ifo.display())
            }
            StardictError::Unsupported64BitIndex(p) => {
                write!(f, "64-bit indices are not supported: {}", p.display())
            }
            StardictError::Corrupt(msg) => write!(f, "corrupt dictionary data: {msg}"),
            StardictError::Io(e) => write!(f, "i/o error: {e}"),
        }
    }
}

impl std::error::Error for StardictError {}

impl From<std::io::Error> for StardictError {
    fn from(e: std::io::Error) -> Self {
        StardictError::Io(e)
    }
}

/// Backing store for the .dict body: mmap for plain files (no RAM copy),
/// decompressed Vec for `.dz`.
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

/// Opens the .dict body. Plain files are memory-mapped so their bytes are
/// never copied into the heap; compressed ones are decompressed once.
fn load_dict_body(path: &Path) -> Result<DictBody, StardictError> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext == "dz" || ext == "gz" {
        return Ok(DictBody::Owned(read_maybe_compressed(path)?));
    }
    let file = fs::File::open(path)?;
    // SAFETY: the mapping is read-only and the file is not modified while the
    // dictionary is open (dictionary paths are treated as immutable data).
    let map = unsafe { memmap2::Mmap::map(&file) }.map_err(|e| {
        StardictError::Corrupt(format!("cannot map {}: {e}", path.display()))
    })?;
    Ok(DictBody::Mapped(map))
}

/// Parsed contents of an .ifo file.
#[derive(Debug, Default, Clone)]
pub struct Ifo {
    pub version: String,
    pub bookname: String,
    pub wordcount: u32,
    pub synwordcount: u32,
    pub idxfilesize: u32,
    pub idxoffsetbits: u32,
    pub sametypesequence: String,
    pub dicttype: String,
    pub description: String,
    pub author: String,
    pub email: String,
    pub website: String,
    pub date: String,
    pub copyright: String,
}

fn parse_ifo(path: &Path) -> Result<Ifo, StardictError> {
    let raw = fs::read(path)?;
    let text = String::from_utf8_lossy(&raw);
    let mut lines = text.lines();

    let magic = lines.next().unwrap_or("").trim_end_matches('\r');
    if magic != "StarDict's dict ifo file" {
        return Err(StardictError::NotIfoFile(path.to_path_buf()));
    }

    let mut ifo = Ifo { idxoffsetbits: 32, ..Default::default() };

    for line in lines {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue; // tolerate malformed comment lines
        };
        match key {
            "version" => ifo.version = value.to_string(),
            "bookname" => ifo.bookname = value.to_string(),
            "wordcount" => ifo.wordcount = parse_u32(path, line)?,
            "synwordcount" => ifo.synwordcount = parse_u32(path, line)?,
            "idxfilesize" => ifo.idxfilesize = parse_u32(path, line)?,
            "idxoffsetbits" => {
                let v = parse_u32(path, line)?;
                if v != 32 && v != 64 {
                    return Err(StardictError::BadField { file: path.to_path_buf(), line: line.into() });
                }
                ifo.idxoffsetbits = v;
            }
            "sametypesequence" => ifo.sametypesequence = value.to_string(),
            "dicttype" => ifo.dicttype = value.to_string(),
            "description" => ifo.description = value.to_string(),
            "author" => ifo.author = value.to_string(),
            "email" => ifo.email = value.to_string(),
            "website" => ifo.website = value.to_string(),
            "date" => ifo.date = value.to_string(),
            "copyright" => ifo.copyright = value.to_string(),
            _ => {}
        }
    }

    if ifo.version.is_empty() {
        return Err(StardictError::NotIfoFile(path.to_path_buf()));
    }
    Ok(ifo)
}

fn parse_u32(path: &Path, line: &str) -> Result<u32, StardictError> {
    line.split_once('=')
        .and_then(|(_, v)| v.trim().parse::<u32>().ok())
        .ok_or_else(|| StardictError::BadField { file: path.to_path_buf(), line: line.into() })
}

/// Reads a possibly-gzipped companion file into memory.
fn read_maybe_compressed(path: &Path) -> Result<Vec<u8>, StardictError> {
    index_cache::read_maybe_compressed_cached(path).map_err(|e| {
        StardictError::Corrupt(format!("cannot read {}: {e}", path.display()))
    })
}

#[derive(Debug)]
struct Entry {
    headword: String,
    offset: u32,
    size: u32,
    /// Original position in the .idx file (.syn references this order).
    file_index: usize,
}

/// A raw (offset, size) pair read from .idx/.syn.
struct RawIdxEntry {
    word: String,
    offset: u32,
    size: u32,
}

fn parse_idx(data: &[u8]) -> Vec<RawIdxEntry> {
    let mut entries = Vec::new();
    let mut pos = 0usize;
    while pos < data.len() {
        let Some(nul) = data[pos..].iter().position(|&b| b == 0) else {
            break;
        };
        let word_bytes = &data[pos..pos + nul];
        pos += nul + 1;
        if pos + 8 > data.len() {
            break;
        }
        let offset = u32::from_be_bytes(data[pos..pos + 4].try_into().unwrap());
        let size = u32::from_be_bytes(data[pos + 4..pos + 8].try_into().unwrap());
        pos += 8;
        let word = String::from_utf8_lossy(word_bytes).into_owned();
        if word.contains("&#") {
            // Decode html-coded headwords (rare, but handled by the C++ too).
            entries.push(RawIdxEntry {
                word: htmlescape::decode_entities(&word),
                offset,
                size,
            });
        } else {
            entries.push(RawIdxEntry { word, offset, size });
        }
    }
    entries
}

fn parse_syn(data: &[u8]) -> Vec<(String, u32)> {
    let mut entries = Vec::new();
    let mut pos = 0usize;
    while pos < data.len() {
        let Some(nul) = data[pos..].iter().position(|&b| b == 0) else {
            break;
        };
        let word = String::from_utf8_lossy(&data[pos..pos + nul]).into_owned();
        pos += nul + 1;
        if pos + 4 > data.len() {
            break;
        }
        let index = u32::from_be_bytes(data[pos..pos + 4].try_into().unwrap());
        pos += 4;
        // Filter out badly converted Babylon dictionaries' slash/dollar entries.
        if word.starts_with('/') && word.contains('$') {
            continue;
        }
        if word.ends_with('$') && word.contains('/') {
            continue;
        }
        entries.push((word, index));
    }
    entries
}

/// A loaded StarDict dictionary.
#[derive(Debug)]
pub struct StardictDictionary {
    ifo: Ifo,
    pub ifo_path: PathBuf,
    name: String,
    dict_data: DictBody,
    /// Entries sorted by folded headword.
    entries: Vec<Entry>,
    /// Lookup table (folded word -> index into `entries`), sorted, including synonyms.
    lookup: Vec<(String, usize)>,
    info: DictInfo,
}

impl StardictDictionary {
    /// Loads the dictionary from its .ifo file.
    pub fn load(ifo_path: &Path) -> Result<Self, StardictError> {
        let ifo = parse_ifo(ifo_path)?;
        if ifo.idxoffsetbits != 32 {
            return Err(StardictError::Unsupported64BitIndex(ifo_path.to_path_buf()));
        }

        let stem = ifo_path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| StardictError::Corrupt("bad .ifo filename".into()))?;
        let dir = ifo_path.parent().unwrap_or_else(|| Path::new("."));

        let idx_path = ["idx", "idx.gz", "idx.dz", "IDX", "IDX.GZ", "IDX.DZ"]
            .iter()
            .map(|ext| dir.join(format!("{stem}.{ext}")))
            .find(|p| p.is_file())
            .ok_or_else(|| StardictError::MissingCompanion { ifo: ifo_path.to_path_buf(), what: "idx" })?;

        let dict_path = ["dict", "dict.dz", "DICT", "dict.DZ"]
            .iter()
            .map(|ext| dir.join(format!("{stem}.{ext}")))
            .find(|p| p.is_file())
            .ok_or_else(|| StardictError::MissingCompanion { ifo: ifo_path.to_path_buf(), what: "dict" })?;

        let syn_path = ["syn", "syn.gz", "syn.dz", "SYN", "SYN.GZ", "SYN.DZ"]
            .iter()
            .map(|ext| dir.join(format!("{stem}.{ext}")))
            .find(|p| p.is_file());

        let idx_data = read_maybe_compressed(&idx_path)?;
        let raw = parse_idx(&idx_data);

        // Fold once for sorting only; the folded string is not retained, which
        // saves one String allocation per headword.
        let mut decorated: Vec<(String, Entry)> = raw
            .into_iter()
            .enumerate()
            .map(|(file_index, raw_entry)| {
                let folded = folding::apply(&raw_entry.word, false);
                let entry = Entry {
                    headword: raw_entry.word,
                    offset: raw_entry.offset,
                    size: raw_entry.size,
                    file_index,
                };
                (folded, entry)
            })
            .collect();
        decorated.sort_by(|a, b| a.0.cmp(&b.0));
        let entries: Vec<Entry> = decorated.into_iter().map(|(_, e)| e).collect();

        // .syn references articles by their position in the .idx file.
        let mut by_file_index = vec![0usize; entries.len()];
        for (sorted_pos, e) in entries.iter().enumerate() {
            by_file_index[e.file_index] = sorted_pos;
        }

        let dict_data = load_dict_body(&dict_path)?;

        // Build lookup table: (folded, entry_index), sorted. Try on-disk cache.
        let cache_key_src: Vec<&Path> = {
            let mut v = vec![idx_path.as_path()];
            if let Some(ref sp) = syn_path { v.push(sp.as_path()); }
            v
        };
        let lookup = if let Ok(ck) = index_cache::CacheKey::for_paths(&cache_key_src) {
            if let Some(cached) = index_cache::load_with_key(&idx_path, &ck) {
                cached
            } else {
                let mut lookup: Vec<(String, usize)> = entries
                    .iter()
                    .enumerate()
                    .map(|(i, e)| (folding::apply(&e.headword, false), i))
                    .collect();
                if let Some(ref syn_path) = syn_path {
                    if ifo.synwordcount > 0 {
                        let syn_data = read_maybe_compressed(syn_path)?;
                        for (word, index) in parse_syn(&syn_data) {
                            if let Some(&entry_index) = by_file_index.get(index as usize) {
                                lookup.push((folding::apply(&word, false), entry_index));
                            }
                        }
                    }
                }
                lookup.sort_by(|a, b| a.0.cmp(&b.0));
                index_cache::save_with_key(&idx_path, &ck, &lookup);
                lookup
            }
        } else {
            let mut lookup: Vec<(String, usize)> = entries
                .iter()
                .enumerate()
                .map(|(i, e)| (folding::apply(&e.headword, false), i))
                .collect();
            if let Some(ref syn_path) = syn_path {
                if ifo.synwordcount > 0 {
                    let syn_data = read_maybe_compressed(syn_path)?;
                    for (word, index) in parse_syn(&syn_data) {
                        if let Some(&entry_index) = by_file_index.get(index as usize) {
                            lookup.push((folding::apply(&word, false), entry_index));
                        }
                    }
                }
            }
            lookup.sort_by(|a, b| a.0.cmp(&b.0));
            lookup
        };

        let name = if ifo.bookname.is_empty() {
            stem.to_string()
        } else {
            ifo.bookname.clone()
        };

        let info = DictInfo {
            id: name.clone(),
            name: name.clone(),
            description: ifo.description.clone(),
            word_count: entries.len(),
            ..Default::default()
        };
        Ok(Self { ifo, ifo_path: ifo_path.to_path_buf(), name, dict_data, entries, lookup, info })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn ifo_path(&self) -> &Path {
        &self.ifo_path
    }

    pub fn ifo(&self) -> &Ifo {
        &self.ifo
    }

    pub fn word_count(&self) -> usize {
        self.entries.len()
    }

    /// Headwords whose folded form starts with `prefix_folded`, up to `max`.
    pub fn search_prefix(&self, prefix_folded: &str, max: usize) -> Vec<String> {
        let start = self.lookup.partition_point(|(w, _)| w.as_str() < prefix_folded);
        self.lookup[start..]
            .iter()
            .take_while(|(w, _)| w.starts_with(prefix_folded))
            .take(max)
            .map(|&(_, idx)| self.entries[idx].headword.clone())
            .collect()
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

    /// Renders the article for entry `index` as an HTML fragment.
    pub fn article(&self, index: usize) -> String {
        let Some(entry) = self.entries.get(index) else {
            return String::new();
        };
        let start = entry.offset as usize;
        let end = start.saturating_add(entry.size as usize);
        let Some(body) = self.dict_data.as_slice().get(start..end) else {
            return format!(
                "<div class=\"sdct_m\"><b>Incorrect offset in .dict (entry {})</b></div>",
                htmlescape::escape(&entry.headword)
            );
        };
        self.render_article(body)
    }

    fn render_article(&self, body: &[u8]) -> String {
        let mut out = String::new();
        let seq = self.ifo.sametypesequence.as_bytes();

        if !seq.is_empty() {
            let mut size = body.len();
            let mut ptr = body;
            for (i, &type_byte) in seq.iter().enumerate() {
                let last = i == seq.len() - 1;
                let mut entry_size = size;
                let consumed;

                if type_byte.is_ascii_lowercase() {
                    if last {
                        entry_size = size;
                    } else {
                        let Some(nul) = ptr.iter().position(|&b| b == 0) else { break };
                        entry_size = nul;
                        consumed = entry_size + 1;
                        out.push_str(&handle_resource(type_byte, &ptr[..entry_size]));
                        ptr = &ptr[consumed..];
                        size -= consumed;
                        continue;
                    }
                } else if type_byte.is_ascii_uppercase() {
                    if !last {
                        if size < 4 {
                            break;
                        }
                        entry_size = u32::from_be_bytes(ptr[..4].try_into().unwrap()) as usize;
                        let consumed = 4 + entry_size;
                        if size < consumed {
                            break;
                        }
                        out.push_str(&handle_resource(type_byte, &ptr[4..4 + entry_size]));
                        ptr = &ptr[consumed..];
                        size -= consumed;
                        continue;
                    }
                } else {
                    break; // non-alpha entry type
                }

                // Last entry: remainder of the buffer.
                out.push_str(&handle_resource(type_byte, ptr));
                let _ = entry_size;
                break;
            }
            return out;
        }

        // The sequence is stored in each article separately.
        let mut rest = body;
        while !rest.is_empty() {
            let type_byte = rest[0];
            if type_byte.is_ascii_lowercase() {
                let Some(nul) = rest[1..].iter().position(|&b| b == 0) else { break };
                out.push_str(&handle_resource(type_byte, &rest[1..1 + nul]));
                let skip = nul + 2;
                if skip > rest.len() {
                    break;
                }
                rest = &rest[skip..];
            } else if type_byte.is_ascii_uppercase() {
                if rest.len() < 5 {
                    break;
                }
                let entry_size = u32::from_be_bytes(rest[1..5].try_into().unwrap()) as usize;
                if rest.len() < 5 + entry_size {
                    break;
                }
                out.push_str(&handle_resource(type_byte, &rest[5..5 + entry_size]));
                rest = &rest[5 + entry_size..];
            } else {
                break;
            }
        }
        out
    }
}

/// Sniffs common image mime types from magic bytes.
fn image_mime(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        b"GIF8" => Some("image/gif"),
        [b'B', b'M', ..] => Some("image/bmp"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        _ => None,
    }
}

fn handle_resource(type_byte: u8, resource: &[u8]) -> String {
    let text = String::from_utf8_lossy(resource);
    match type_byte {
        b'm' => format!("<div class=\"sdct_m\">{}</div>", htmlescape::preformat(&text, false)),
        b'l' => {
            let decoded = if std::str::from_utf8(resource).is_ok() {
                text.into_owned()
            } else {
                encoding_rs::WINDOWS_1252.decode(resource).0.into_owned()
            };
            format!("<div class=\"sdct_l\">{}</div>", htmlescape::preformat(&decoded, false))
        }
        b'h' => format!("<div class=\"sdct_h\">{text}</div>"),
        b'x' => crate::xdxf2html::convert_stardict(&text),
        b'g' => format!(
            "<div class=\"sdct_g\">{}</div>",
            pango_to_html(&text)
        ),
        b't' | b'y' | b'w' | b'n' | b'r' | b'k' => {
            format!("<div class=\"sdct_{}\">{}</div>", type_byte as char, htmlescape::escape(&text))
        }
        b'W' => "<div class=\"sdct_W\">(an embedded .wav file)</div>".to_string(),
        b'P' => {
            // Embedded picture: sniff mime from magic bytes, emit data: URI
            match image_mime(resource) {
                Some(mime) => {
                    use base64::Engine;
                    let encoded = base64::engine::general_purpose::STANDARD.encode(resource);
                    format!("<img src=\"data:{mime};base64,{encoded}\">")
                }
                None => "<div class=\"sdct_P\">(an embedded picture file)</div>".to_string(),
            }
        }
        _ => {
            if type_byte.is_ascii_lowercase() {
                format!(
                    "<b>Unknown textual entry type {}:</b> {}<br>",
                    type_byte as char,
                    htmlescape::escape(&text)
                )
            } else {
                format!("<b>Unknown blob entry type {}</b><br>", type_byte as char)
            }
        }
    }
}

/// Minimal Pango markup → HTML translation: newline → <br>,
/// span style attributes passed through when they are simple
/// `font=`/`foreground=` pairs.
fn pango_to_html(text: &str) -> String {
    let escaped_newlines = text.replace('\n', "<br>");
    // Strip unknown span attributes; keep the tag skeleton intact.
    let mut out = String::with_capacity(escaped_newlines.len());
    let mut rest = escaped_newlines.as_str();
    while let Some(lt) = rest.find("<span") {
        out.push_str(&rest[..lt]);
        match rest[lt..].find('>') {
            Some(gt) => {
                out.push_str("<span>");
                rest = &rest[lt + gt + 1..];
            }
            None => {
                out.push_str(&rest[lt..]);
                return out;
            }
        }
    }
    out.push_str(rest);
    out
}

impl Dictionary for StardictDictionary {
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
        Ok(Article {
            html: StardictDictionary::article(self, id.0 as usize),
            css: None,
            kind: ArticleKind::Html,
        })
    }

    fn resource(&self, name: &str) -> DictResult<Option<Bytes>> {
        Ok(crate::resource::stardict_resource(self.ifo_path(), name).map(|v| Arc::<[u8]>::from(v)))
    }
}
