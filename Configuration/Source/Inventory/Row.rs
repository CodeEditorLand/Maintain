//! # Inventory::Row: one manifest as the inventory reports it
//!
//! ## Contract
//!
//! - `InventoryRowRow` carries one row: `Kind`, absolute `Path`, and
//!   `Name`/`Version`.
//! - `MUST` represent an undeclared name or version as `None`, never an
//!   invented value (mechanism: `Option<String>` fields).
//! - `MUST` report only what the manifest declares or the workspace version it
//!   inherits, never a registry answer.
//!
//! ## Limits
//!
//! - Declaration only: reading, classifying and printing live under
//!   `Inventory::Manifest`.
//! - Does not validate that `Path` is absolute or that `Kind` matches the file
//!   at `Path`; the producer supplies both.

/// One manifest as the inventory reports it.
#[derive(Debug, Clone)]
pub struct InventoryRowRow {
	/// Which ecosystem owns the manifest.
	pub Kind: Kind::ManifestKindEnum,

	/// The absolute path of the manifest file.
	pub Path: PathBuf,

	/// The name the manifest declares, or none when it declares none.
	pub Name: Option<String>,

	/// The version the manifest declares, or none when it declares none.
	pub Version: Option<String>,
}

use std::path::PathBuf;

use ::Manifest::Kind;
