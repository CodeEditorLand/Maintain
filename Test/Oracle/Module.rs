//! # Test::Oracle::Module: Module cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ExportsRecordNamedAndDefaultForms`,
//!   `ImportsRecordSpecifierNamesAndTypeOnly`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Module/ExportsRecordNamedAndDefaultForms.rs"]
pub mod ExportsRecordNamedAndDefaultForms;

#[path = "Module/ImportsRecordSpecifierNamesAndTypeOnly.rs"]
pub mod ImportsRecordSpecifierNamesAndTypeOnly;
