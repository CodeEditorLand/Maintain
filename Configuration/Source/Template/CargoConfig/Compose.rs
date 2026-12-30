//! # Template::CargoConfig::Compose: parse and compose the Cargo config document
//!
//! ## Contract
//!
//! - `Parse::Fn(Source, Label) -> Result<DocumentMut, String>`: parse a TOML
//!   source with `toml_edit`, preserving comments and ordering.
//! - `Compose::Fn() -> Result<String, String>`: compose the workspace-root
//!   document: parsed head and parsed tail. The head owns the workspace hot
//!   crate tables; no Element carries its own profile table.
//!
//! ## Limits
//!
//! - Does not write files; `Project::Write::Fn` owns projection.
//!
//! Schema index: `Compose` declares its two leaves.

pub mod Compose;

pub mod Parse;
