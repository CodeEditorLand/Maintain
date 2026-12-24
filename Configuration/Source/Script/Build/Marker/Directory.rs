//! # Script::Build::Marker::Directory: Directory leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Create`, `Remove`, `Write`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Create;

pub mod Remove;

pub mod Write;
