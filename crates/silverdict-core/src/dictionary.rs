//! Common dictionary interface implemented by all format readers,
//! plus a loader that dispatches on file extension.

use crate::aard::{AardDictionary, AardError};
use crate::bgl::{BglDictionary, BglError};
use crate::dictd::{DictdDictionary, DictdError};
use crate::stardict::{StardictDictionary, StardictError};
use std::fmt;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Opaque article handle. Format modules may encode offset/block+offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntryId(pub u64);

/// Shared bytes for article/resource payloads.
pub type Bytes = Arc<[u8]>;

/// Cancellation token for long-running lookups.
#[derive(Debug, Clone, Default)]
pub struct CancelFlag(Arc<AtomicBool>);

impl CancelFlag {
    pub fn new() -> Self {
        Self(Arc::new(AtomicBool::new(false)))
    }
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

pub trait Cancel: Send + Sync {
    fn is_cancelled(&self) -> bool;
}

impl Cancel for CancelFlag {
    fn is_cancelled(&self) -> bool {
        CancelFlag::is_cancelled(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LookupMode {
    #[default]
    Prefix,
    Exact,
}

#[derive(Debug, Clone)]
pub struct Query {
    pub text: String,
    pub folded: String,
    pub mode: LookupMode,
    pub max: usize,
}

impl Query {
    pub fn prefix(text: impl Into<String>, max: usize) -> Self {
        let text = text.into();
        let folded = crate::folding::apply(&text, false);
        Self { text, folded, mode: LookupMode::Prefix, max }
    }
    pub fn exact(text: impl Into<String>) -> Self {
        let text = text.into();
        let folded = crate::folding::apply(&text, false);
        Self { text, folded, mode: LookupMode::Exact, max: usize::MAX }
    }
}

#[derive(Debug, Clone)]
pub struct Hit {
    pub headword: String,
    pub entry: EntryId,
}

#[derive(Debug, Clone, Default)]
pub struct DictInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub source_lang: String,
    pub target_lang: String,
    pub word_count: usize,
}

#[derive(Debug, Clone)]
pub struct Article {
    pub html: String,
    pub css: Option<String>,
    pub kind: ArticleKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ArticleKind {
    #[default]
    Html,
}

#[derive(Debug)]
pub enum DictError {
    NotFound,
    Io(std::io::Error),
    Format(String),
    Cancelled,
}

impl fmt::Display for DictError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DictError::NotFound => write!(f, "not found"),
            DictError::Io(e) => write!(f, "{e}"),
            DictError::Format(e) => write!(f, "{e}"),
            DictError::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::error::Error for DictError {}

impl From<std::io::Error> for DictError {
    fn from(e: std::io::Error) -> Self {
        DictError::Io(e)
    }
}

pub type DictResult<T> = Result<T, DictError>;

/// A dictionary instance able to look up folded headwords and render articles.
pub trait Dictionary: fmt::Debug + Send + Sync {
    fn info(&self) -> DictInfo;
    fn lookup(&self, q: &Query, cancel: &dyn Cancel) -> DictResult<Vec<Hit>>;
    fn article(&self, id: EntryId) -> DictResult<Article>;
    fn resource(&self, name: &str) -> DictResult<Option<Bytes>>;
}

// Format Dictionary impls live in their modules (v2).

#[derive(Debug)]
pub enum LoadError {
    UnsupportedFormat(std::path::PathBuf),
    Stardict(StardictError),
    Dictd(DictdError),
    Aard(AardError),
    Bgl(BglError),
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
            LoadError::Bgl(e) => write!(f, "{e}"),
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
        "bgl" => Ok(Box::new(BglDictionary::load(path).map_err(LoadError::Bgl)?)),
        _ => Err(LoadError::UnsupportedFormat(path.to_path_buf())),
    }
}

/// File dialog filters for all supported dictionary descriptor files.
pub const DICTIONARY_FILTERS: &[(&str, &[&str])] = &[
    ("Dictionaries (*.ifo, *.index, *.aar, *.bgl)", &["ifo", "index", "aar", "bgl"]),
    ("StarDict (*.ifo)", &["ifo"]),
    ("Dictd (*.index)", &["index"]),
    ("Aard2 (*.aar)", &["aar"]),
    ("Babylon (*.bgl)", &["bgl"]),
];
