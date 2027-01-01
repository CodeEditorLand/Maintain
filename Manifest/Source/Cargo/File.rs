//! # Manifest::Cargo::File: a `Cargo.toml` split into lines and its entries
//!
//! ## Contract
//!
//! - `CargoFile`: a `Cargo.toml` as `Path`, `Lines` split on `\n`, and
//!   recognised dependency `Entries`.
//! - `Lines` MUST join with `\n` to reproduce the file exactly.
//! - `Entries` MUST index lines in `Lines`.
//!
//! ## Limits
//!
//! - Does not know whether the file is a workspace root, a member or neither.
//! - Does not parse TOML; `Entries` is a view over `Lines`.
//!
//! Because: a write must leave every byte it did not decide alone.

/// A `Cargo.toml` split into lines and the entries found in them.
#[derive(Debug, Clone)]
pub struct CargoFile {
	/// The absolute path of the file.
	pub Path: PathBuf,

	/// The file split on `\n`, so joining them reproduces it exactly.
	pub Lines: Vec<String>,

	/// Every dependency declaration the scanner recognised.
	pub Entries: Vec<Entry::CargoEntryRow>,
}

// Canonical ManifestCargoFile Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	CargoFileKind,
	"ManifestCargoFile",
	CargoFile,
	Columns = ["Path", "Lines", "Entries"]
);

/// Canonical Container row for one CargoFile.
pub type CargoFileContainer = Carrier::Row<CargoFileKind>;

impl CargoFile {
	/// Wraps this CargoFile row as one canonical Container row.
	pub fn As_Container(&self) -> CargoFileContainer {
		CargoFileContainer::From_Body(
			String::from("ManifestCargoFile"),
			self.clone(),
		)
	}
}

use std::path::PathBuf;

use crate::Cargo::Entry;
