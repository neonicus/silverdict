//! SilverDict core dictionary engine (Rust port).
//!
//! This crate is the Rust counterpart of the original C++/Qt engine.
//! Scope of the port so far: Unicode folding tables, HTML escaping,
//! wildcard translation and the StarDict format reader.

pub mod folding;
mod folding_tables;
pub mod htmlescape;
pub mod wildcard;
pub mod stardict;
pub mod dictd;
pub mod aard;
pub mod bgl;
pub mod xdxf2html;
pub mod resource;
pub mod index_cache;
mod dictionary;

pub use dictionary::{
    load_dictionary, Article, ArticleKind, Bytes, Cancel, CancelFlag, DictError, DictInfo, DictResult,
    Dictionary, EntryId, Hit, LoadError, LookupMode, Query, DICTIONARY_FILTERS,
};
pub use stardict::{StardictDictionary, StardictError};
pub use bgl::{BglDictionary, BglError};
