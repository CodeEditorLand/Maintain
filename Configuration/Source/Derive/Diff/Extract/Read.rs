//! # Derive::Diff::Extract::Read: the realization reader and its helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Declarations`, `Extractor`, `Form`, `Members`, `Statement`, `Unwrap`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Declarations;

pub mod Extractor;

pub mod Form;

pub mod Members;

pub mod Statement;

pub mod Unwrap;
