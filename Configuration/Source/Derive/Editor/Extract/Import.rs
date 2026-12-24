//! # Derive::Editor::Extract::Import: the import reader and its records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Has`, `Import`, `Imports`, `Probe`, `Read`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Has;

pub mod Import;

pub mod Imports;

pub mod Probe;

pub mod Read;
