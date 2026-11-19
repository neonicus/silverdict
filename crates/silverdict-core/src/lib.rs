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

pub use stardict::{StardictDictionary, StardictError};
