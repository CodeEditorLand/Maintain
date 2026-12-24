//! # Template::CargoConfig::Compose: parse and compose the Cargo config document
//!
//! ## Contract
//!
//! - `Parse::Fn(Source, Label) -> Result<DocumentMut, String>`: parse a TOML
//!   source with `toml_edit`, preserving comments and ordering.
//! - `Hot_Text::Fn(Hot) -> Result<String, String>`: render `Hot` as a TOML
//!   fragment without a leading blank line.
//! - `Compose::Fn(Hot) -> Result<String, String>`: compose the workspace-root
//!   document: parsed head, `Hot` tables, parsed tail.
//!
//! ## Limits
//!
//! - Does not write files; `Project::Write::Fn` owns projection.
//!
//! Schema index: `Compose` declares its three leaves.

pub mod Compose;

pub mod Hot_Text;

pub mod Parse;
