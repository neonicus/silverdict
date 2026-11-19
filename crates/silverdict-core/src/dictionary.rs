//! Common dictionary interface implemented by all format readers,
//! plus a loader that dispatches on file extension.

use crate::aard::{AardDictionary, AardError};
use crate::dictd::{DictdDictionary, DictdError};
use crate::stardict::{StardictDictionary, StardictError};
use std::fmt;
use std::path::Path;

/// A dictionary instance able to look up folded headwords and render articles.
pub trait Dictionary: std::fmt::Debug {
    fn name(&self) -> &str;
    fn word_count(&self) -> usize;

    /// Headwords whose folded form starts with `prefix_folded` (pre-folded by caller).
    fn search_prefix(&self, prefix_folded: &str, max: usize) -> Vec<String>;

    /// Indices of articles matching `query` exactly (after folding).
    fn lookup_exact(&self, query: &str) -> Vec<usize>;

    /// Renders the article at `index` (as returned by `lookup_exact`) to HTML.
    fn article(&self, index: usize) -> String;

    /// Reads an embedded resource (image/audio) by filename.
    fn resource(&self, name: &str) -> Option<Vec<u8>>;
}

impl Dictionary for AardDictionary {
    fn name(&self) -> &str {
        AardDictionary::name(self)
    }
    fn word_count(&self) -> usize {
        AardDictionary::word_count(self)
    }
    fn search_prefix(&self, prefix_folded: &str, max: usize) -> Vec<String> {
        AardDictionary::search_prefix(self, prefix_folded, max)
    }
    fn lookup_exact(&self, query: &str) -> Vec<usize> {
        AardDictionary::lookup_exact(self, query)
    }
    fn article(&self, index: usize) -> String {
        AardDictionary::article(self, index)
    }
    fn resource(&self, _name: &str) -> Option<Vec<u8>> {
        None
    }
}

impl Dictionary for StardictDictionary {
    fn name(&self) -> &str {
        StardictDictionary::name(self)
    }
    fn word_count(&self) -> usize {
        StardictDictionary::word_count(self)
    }
    fn search_prefix(&self, prefix_folded: &str, max: usize) -> Vec<String> {
        StardictDictionary::search_prefix(self, prefix_folded, max)
    }
    fn lookup_exact(&self, query: &str) -> Vec<usize> {
        StardictDictionary::lookup_exact(self, query)
    }
    fn article(&self, index: usize) -> String {
        StardictDictionary::article(self, index)
    }
    fn resource(&self, name: &str) -> Option<Vec<u8>> {
        crate::resource::stardict_resource(self.ifo_path(), name)
    }
}

impl Dictionary for DictdDictionary {
    fn name(&self) -> &str {
        DictdDictionary::name(self)
    }
    fn word_count(&self) -> usize {
        DictdDictionary::word_count(self)
    }
    fn search_prefix(&self, prefix_folded: &str, max: usize) -> Vec<String> {
        DictdDictionary::search_prefix(self, prefix_folded, max)
    }
    fn lookup_exact(&self, query: &str) -> Vec<usize> {
        DictdDictionary::lookup_exact(self, query)
    }
    fn article(&self, index: usize) -> String {
        DictdDictionary::article(self, index)
    }
    fn resource(&self, name: &str) -> Option<Vec<u8>> {
        crate::resource::dictd_resource(self.index_path(), name)
    }
}

#[derive(Debug)]
pub enum LoadError {
    UnsupportedFormat(std::path::PathBuf),
    Stardict(StardictError),
    Dictd(DictdError),
    Aard(AardError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::UnsupportedFormat(p) => {
                write!(f, "unsupported dictionary format: {}", p.display())
            }
            LoadError::Stardict(e) => write!(f, "{e}"),
            LoadError::Dictd(e) => write!(f, "{e}"),
            LoadError::Aard(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for LoadError {}

/// Loads a dictionary from its descriptor file (.ifo for StarDict,
/// .index for Dictd), dispatching on the extension.
pub fn load_dictionary(path: &Path) -> Result<Box<dyn Dictionary>, LoadError> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "ifo" => Ok(Box::new(StardictDictionary::load(path).map_err(LoadError::Stardict)?)),
        "index" => Ok(Box::new(DictdDictionary::load(path).map_err(LoadError::Dictd)?)),
        "aar" => Ok(Box::new(AardDictionary::load(path).map_err(LoadError::Aard)?)),
        _ => Err(LoadError::UnsupportedFormat(path.to_path_buf())),
    }
}

/// File dialog filters for all supported dictionary descriptor files.
pub const DICTIONARY_FILTERS: &[(&str, &[&str])] = &[
    ("Dictionaries (*.ifo, *.index, *.aar)", &["ifo", "index", "aar"]),
    ("StarDict (*.ifo)", &["ifo"]),
    ("Dictd (*.index)", &["index"]),
    ("Aard2 (*.aar)", &["aar"]),
];
