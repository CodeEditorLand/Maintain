//! # Derive::Editor::Extract::Import: the import reader and its records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Has`, `Import`, `Imports`, `Probe`, `Read`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Import/Has.rs"]
pub mod Has;

#[path = "Import/Import.rs"]
pub mod Import;

#[path = "Import/Imports.rs"]
pub mod Imports;

#[path = "Import/Probe.rs"]
pub mod Probe;

#[path = "Import/Read.rs"]
pub mod Read;
