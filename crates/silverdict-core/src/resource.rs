//! Resource (images, audio) lookup for dictionary packages,
//! ported from `indexedzip.cc` + the resource-lookup paths in
//! `stardict.cc` / `dictdfiles.cc`.
//!
//! Resolution order per format:
//!   StarDict: <dict_dir>/res.zip → <dict_dir>/<name>
//!   Dictd:    <index_path>.files/<name> → <dict_dir>/<name>
//!
//! Names inside res.zip match the filenames used by articles (case-insensitive).

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Open res.zip once, read entries on demand.
pub struct ResourceZip {
    path: PathBuf,
    names: HashMap<String, String>, // lowercase name → entry name
    archive: Mutex<zip::ZipArchive<fs::File>>,
}

impl std::fmt::Debug for ResourceZip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResourceZip").field("path", &self.path).finish_non_exhaustive()
    }
}

impl ResourceZip {
    /// Opens the zip if it exists and is a valid archive.
    pub fn open(path: &Path) -> Option<Self> {
        let file = fs::File::open(path).ok()?;
        let mut archive = zip::ZipArchive::new(file).ok()?;
        let mut names = HashMap::with_capacity(archive.len());
        for i in 0..archive.len() {
            if let Ok(entry) = archive.by_index(i) {
                names.insert(entry.name().to_ascii_lowercase(), entry.name().to_string());
            }
        }
        Some(Self { path: path.to_path_buf(), names, archive: Mutex::new(archive) })
    }

    /// Reads a resource by filename (case-insensitive); falls back to
    /// basename match for nested paths.
    pub fn read(&self, name: &str) -> Option<Vec<u8>> {
        let key = name.to_ascii_lowercase().replace('\\', "/");
        let entry_name = self
            .names
            .get(&key)
            .cloned()
            .or_else(|| key.rsplit('/').next().and_then(|base| self.names.get(base).cloned()))?;
        let mut archive = self.archive.lock().ok()?;
        let mut entry = archive.by_name(&entry_name).ok()?;
        let mut out = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut out).ok()?;
        Some(out)
    }

    pub fn has_file(&self, name: &str) -> bool {
        self.names.contains_key(&name.to_ascii_lowercase().replace('\\', "/"))
    }
}



/// Strips path traversal from a resource name; keeps the final two components max.
fn sanitize_name(name: &str) -> PathBuf {
    let cleaned: Vec<&str> = name
        .split(['/', '\\'])
        .filter(|part| !part.is_empty() && *part != "." && *part != "..")
        .collect();
    let keep: Vec<&str> = if cleaned.len() > 2 {
        cleaned[cleaned.len() - 2..].to_vec()
    } else {
        cleaned
    };
    PathBuf::from(keep.join(std::path::MAIN_SEPARATOR_STR))
}

/// Finds the res.zip next to the given dictionary descriptor file.
pub fn find_res_zip(descriptor: &Path) -> Option<PathBuf> {
    let dir = descriptor.parent()?;
    let candidate = dir.join("res.zip");
    candidate.is_file().then_some(candidate)
}

/// StarDict resource lookup: res.zip → loose file next to dictionary.
pub fn stardict_resource(ifo: &Path, name: &str) -> Option<Vec<u8>> {
    let dir = ifo.parent()?;
    if let Some(zip_path) = find_res_zip(ifo) {
        if let Some(zip) = ResourceZip::open(&zip_path) {
            if let Some(bytes) = zip.read(name) {
                return Some(bytes);
            }
        }
    }
    let loose = dir.join(sanitize_name(name));
    fs::read(loose).ok()
}

/// Dictd resource lookup: <index>.files/<name> → <dictdir>/<name>.
pub fn dictd_resource(index: &Path, name: &str) -> Option<Vec<u8>> {
    let mut files_dir = index.to_path_buf().into_os_string();
    files_dir.push(".files");
    let files_dir = PathBuf::from(files_dir);
    if files_dir.is_dir() {
        let path = files_dir.join(sanitize_name(name));
        if let Ok(bytes) = fs::read(&path) {
            return Some(bytes);
        }
    }
    let dir = index.parent()?;
    let loose = dir.join(sanitize_name(name));
    fs::read(loose).ok()
}


