//! # Format::Integrity::Scan: structural scans over one root and over format targets
//!
//! ## Contract
//!
//! - `Files::Fn(Root) -> Result<(), String>`: parse every first-party Rust and
//!   TypeScript/JavaScript file under every `Source` and `Configuration/Source`
//!   directory discovered below `Element` and `Substrate`, honoring workspace
//!   excludes; return the joined structural errors.
//! - `Targets::Fn(Targets) -> Result<(), String>`: parse every Rust and
//!   TypeScript/JavaScript target in one format target list; return the joined
//!   structural errors.
//!
//! ## Limits
//!
//! - Source-root discovery skips build, generated, documentation and test trees
//!   below the crate subtrees; format targets cover the remaining walked files.
//! - Parse only; no type checking.

pub mod Files;

pub mod Targets;
