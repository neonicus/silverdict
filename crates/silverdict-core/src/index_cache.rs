//! Persistent on-disk cache for folded lookup tables.
//!
//! Cache key: canonical path + mtime + len of the source file. Value: sorted
//! `Vec<(folded_key, entry_index)>` serialized as a compact binary blob.
//! Format (little-endian), versioned:
//!   magic[8] = b"SDICTIDX"
//!   u32 version = 1
//!   u64 src_len
//!   i64 src_mtime_secs
//!   i32 src_mtime_nanos
//!   u32 entry_count
//!   repeated entry_count:
//!     u32 key_len
//!     [u8; key_len]
//!     u32 value
//!
//! This is an arena-friendly sequential format; mmap/fst can replace the read
//! path later without changing the cache-key contract.

use flate2::read::GzDecoder;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const MAGIC: &[u8; 8] = b"SDICTIDX";
const VERSION: u32 = 1;

#[derive(Debug, Clone)]
pub struct CacheKey {
    pub src_len: u64,
    pub mtime_secs: i64,
    pub mtime_nanos: i32,
}

impl CacheKey {
    pub fn for_path(path: &Path) -> std::io::Result<Self> {
        let meta = fs::metadata(path)?;
        let mtime = meta.modified().unwrap_or(UNIX_EPOCH);
        let dur = mtime.duration_since(UNIX_EPOCH).unwrap_or_default();
        Ok(Self {
            src_len: meta.len(),
            mtime_secs: dur.as_secs() as i64,
            mtime_nanos: dur.subsec_nanos() as i32,
        })
    }

    /// Composite key from multiple source files (order matters).
    pub fn for_paths(paths: &[&Path]) -> std::io::Result<Self> {
        let mut h: u64 = 1469598103934665603;
        let mut total_len = 0u64;
        for p in paths {
            let k = Self::for_path(p)?;
            for b in k.src_len.to_le_bytes() { h ^= b as u64; h = h.wrapping_mul(1099511628211); }
            for b in k.mtime_secs.to_le_bytes() { h ^= b as u64; h = h.wrapping_mul(1099511628211); }
            for b in k.mtime_nanos.to_le_bytes() { h ^= b as u64; h = h.wrapping_mul(1099511628211); }
            total_len = total_len.wrapping_add(k.src_len);
        }
        Ok(Self { src_len: total_len, mtime_secs: h as i64, mtime_nanos: (h >> 32) as i32 })
    }
}

fn cache_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| dirs_next_fallback())?;
    Some(base.join("SilverDict").join("cache").join("idx-v1"))
}

fn dirs_next_fallback() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".silverdict"))
}

/// Stable cache file name for a source descriptor path.
pub fn cache_path_for(source: &Path) -> Option<PathBuf> {
    let dir = cache_dir()?;
    let canon = fs::canonicalize(source).unwrap_or_else(|_| source.to_path_buf());
    let mut hash: u64 = 1469598103934665603; // FNV-1a
    for b in canon.to_string_lossy().as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(1099511628211);
    }
    let name = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("dict");
    Some(dir.join(format!("{name}-{hash:016x}.sdx")))
}

pub fn load(source: &Path) -> Option<Vec<(String, usize)>> {
    let key = CacheKey::for_path(source).ok()?;
    load_with_key(source, &key)
}

pub fn load_with_key(cache_name_source: &Path, key: &CacheKey) -> Option<Vec<(String, usize)>> {
    let path = cache_path_for(cache_name_source)?;
    let data = fs::read(path).ok()?;
    decode(&data, key).ok()
}

pub fn save(source: &Path, entries: &[(String, usize)]) {
    let Ok(key) = CacheKey::for_path(source) else { return };
    save_with_key(source, &key, entries);
}

pub fn save_with_key(cache_name_source: &Path, key: &CacheKey, entries: &[(String, usize)]) {
    let Some(path) = cache_path_for(cache_name_source) else { return };
    let Some(parent) = path.parent() else { return };
    if fs::create_dir_all(parent).is_err() {
        return;
    }
    let mut buf = Vec::with_capacity(32 + entries.len() * 16);
    buf.extend_from_slice(MAGIC);
    buf.extend_from_slice(&VERSION.to_le_bytes());
    buf.extend_from_slice(&key.src_len.to_le_bytes());
    buf.extend_from_slice(&key.mtime_secs.to_le_bytes());
    buf.extend_from_slice(&key.mtime_nanos.to_le_bytes());
    buf.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for (k, v) in entries {
        let kb = k.as_bytes();
        buf.extend_from_slice(&(kb.len() as u32).to_le_bytes());
        buf.extend_from_slice(kb);
        buf.extend_from_slice(&(*v as u32).to_le_bytes());
    }
    let tmp = path.with_extension("sdx.tmp");
    if let Ok(mut f) = fs::File::create(&tmp) {
        if f.write_all(&buf).is_ok() && f.flush().is_ok() {
            let _ = fs::rename(tmp, path);
        }
    }
    evict_if_needed();
}

const BLOB_MAGIC: &[u8; 8] = b"SDICTBLB";
const BLOB_VERSION: u32 = 1;

fn blob_cache_path_for(source: &Path) -> Option<PathBuf> {
    cache_path_for(source).map(|p| p.with_extension("sdb"))
}

pub fn load_blob(source: &Path) -> Option<Vec<u8>> {
    let key = CacheKey::for_path(source).ok()?;
    let path = blob_cache_path_for(source)?;
    let data = fs::read(path).ok()?;
    let mut p = 0usize;
    let take = |p: &mut usize, n: usize| -> Option<&[u8]> {
        if *p + n > data.len() { return None; }
        let s = &data[*p..*p + n];
        *p += n;
        Some(s)
    };
    if take(&mut p, 8)? != BLOB_MAGIC { return None; }
    let ver = u32::from_le_bytes(take(&mut p, 4)?.try_into().ok()?);
    if ver != BLOB_VERSION { return None; }
    let src_len = u64::from_le_bytes(take(&mut p, 8)?.try_into().ok()?);
    let mtime_secs = i64::from_le_bytes(take(&mut p, 8)?.try_into().ok()?);
    let mtime_nanos = i32::from_le_bytes(take(&mut p, 4)?.try_into().ok()?);
    if src_len != key.src_len || mtime_secs != key.mtime_secs || mtime_nanos != key.mtime_nanos { return None; }
    let len = u64::from_le_bytes(take(&mut p, 8)?.try_into().ok()?) as usize;
    let payload = take(&mut p, len)?;
    Some(payload.to_vec())
}

pub fn save_blob(source: &Path, payload: &[u8]) {
    let Ok(key) = CacheKey::for_path(source) else { return };
    let Some(path) = blob_cache_path_for(source) else { return };
    let Some(parent) = path.parent() else { return };
    if fs::create_dir_all(parent).is_err() { return; }
    let mut buf = Vec::with_capacity(40 + payload.len());
    buf.extend_from_slice(BLOB_MAGIC);
    buf.extend_from_slice(&BLOB_VERSION.to_le_bytes());
    buf.extend_from_slice(&key.src_len.to_le_bytes());
    buf.extend_from_slice(&key.mtime_secs.to_le_bytes());
    buf.extend_from_slice(&key.mtime_nanos.to_le_bytes());
    buf.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    buf.extend_from_slice(payload);
    let tmp = path.with_extension("sdb.tmp");
    if let Ok(mut f) = fs::File::create(&tmp) {
        if f.write_all(&buf).is_ok() && f.flush().is_ok() {
            let _ = fs::rename(tmp, path);
        }
    }
    evict_if_needed();
}

/// Reads a file, decompressing .gz/.dz with on-disk cache for decompressed bytes.
pub fn read_maybe_compressed_cached(path: &Path) -> std::io::Result<Vec<u8>> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let compressed = ext == "gz" || ext == "dz";
    let raw = fs::read(path)?;
    if !compressed {
        return Ok(raw);
    }
    if let Some(cached) = load_blob(path) {
        return Ok(cached);
    }
    let mut out = Vec::with_capacity(raw.len() * 4);
    GzDecoder::new(&raw[..]).read_to_end(&mut out)?;
    save_blob(path, &out);
    Ok(out)
}

const CACHE_MAX_BYTES: u64 = 256 * 1024 * 1024;
const CACHE_TARGET_BYTES: u64 = 200 * 1024 * 1024;

fn evict_if_needed() {
    let Some(dir) = cache_dir() else { return };
    let Ok(rd) = fs::read_dir(&dir) else { return };
    let mut files: Vec<(PathBuf, u64, std::time::SystemTime)> = Vec::new();
    let mut total = 0u64;
    for e in rd.flatten() {
        let Ok(meta) = e.metadata() else { continue };
        if !meta.is_file() { continue; }
        let modified = meta.modified().unwrap_or(UNIX_EPOCH);
        total += meta.len();
        files.push((e.path(), meta.len(), modified));
    }
    if total <= CACHE_MAX_BYTES { return; }
    files.sort_by_key(|(_, _, m)| *m);
    for (p, len, _) in files {
        if total <= CACHE_TARGET_BYTES { break; }
        if fs::remove_file(&p).is_ok() {
            total = total.saturating_sub(len);
        }
    }
}

fn decode(data: &[u8], expected: &CacheKey) -> Result<Vec<(String, usize)>, &'static str> {
    let mut p = 0usize;
    let take = |p: &mut usize, n: usize| -> Result<&[u8], &'static str> {
        if *p + n > data.len() { return Err("eof"); }
        let s = &data[*p..*p + n];
        *p += n;
        Ok(s)
    };
    if take(&mut p, 8)? != MAGIC { return Err("magic"); }
    let ver = u32::from_le_bytes(take(&mut p, 4)?.try_into().unwrap());
    if ver != VERSION { return Err("ver"); }
    let src_len = u64::from_le_bytes(take(&mut p, 8)?.try_into().unwrap());
    let mtime_secs = i64::from_le_bytes(take(&mut p, 8)?.try_into().unwrap());
    let mtime_nanos = i32::from_le_bytes(take(&mut p, 4)?.try_into().unwrap());
    if src_len != expected.src_len || mtime_secs != expected.mtime_secs || mtime_nanos != expected.mtime_nanos {
        return Err("key");
    }
    let count = u32::from_le_bytes(take(&mut p, 4)?.try_into().unwrap()) as usize;
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let klen = u32::from_le_bytes(take(&mut p, 4)?.try_into().unwrap()) as usize;
        let kbytes = take(&mut p, klen)?;
        let k = std::str::from_utf8(kbytes).map_err(|_| "utf8")?.to_string();
        let v = u32::from_le_bytes(take(&mut p, 4)?.try_into().unwrap()) as usize;
        out.push((k, v));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let dir = std::env::temp_dir().join(format!("sdx-cache-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let src = dir.join("src.ifo");
        fs::write(&src, "hello").unwrap();
        let entries = vec![("hello".to_string(), 0usize), ("world".to_string(), 1usize)];
        save(&src, &entries);
        let loaded = load(&src).expect("cached");
        assert_eq!(loaded, entries);
        // mutate source -> key mismatch
        fs::write(&src, "hello!").unwrap();
        assert!(load(&src).is_none());
        let _ = fs::remove_dir_all(dir);
    }
}