//! # Manifest::Cargo::Entry: one dependency declaration of a `Cargo.toml`
//!
//! ## Contract
//!
//! - `CargoEntryRow`: one Cargo dependency declaration: `Name`, `Section`,
//!   `Version`, `Exact` and zero-based `Line`.
//! - `Exact` is `true` when the declared version starts with `=`; `Version` is
//!   `None` when the declaration names none.
//! - `Line` MUST index the declaration's starting line in the scanned
//!   `File::CargoFile::Lines`.
//!
//! ## Limits
//!
//! - Does not parse a semantic version or validate `Version`; the string is
//!   kept as the file holds it.
//! - Does not rewrite the file; `SetVersion` owns the edit.
//!
//! Because: a write must reach one version token without re-serialising the
//! manifest.

/// One dependency declaration of a `Cargo.toml`.
#[derive(Debug, Clone)]
pub struct CargoEntryRow {
	/// The dependency name, as the key of the declaration.
	pub Name: String,

	/// The section header the declaration sits under.
	pub Section: String,

	/// The version string the declaration names, if it names one.
	pub Version: Option<String>,

	/// Whether the version was already pinned with a leading `=`.
	pub Exact: bool,

	/// The zero-based line the declaration starts on.
	pub Line: usize,
}

/// Validates one CargoEntryRow row: Name is required.
pub fn Validate_CargoEntryRow(Body: &CargoEntryRow) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("ManifestCargoEntryRow: Name is required"));
	}

	Ok(())
}

// Canonical ManifestCargoEntryRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	CargoEntryRowKind,
	"ManifestCargoEntryRow",
	CargoEntryRow,
	Columns = ["Name", "Section", "Version", "Exact", "Line"],
	Validate = Validate_CargoEntryRow
);

/// Canonical Container row for one CargoEntryRow.
pub type CargoEntryRowContainer = Carrier::Row<CargoEntryRowKind>;

impl CargoEntryRow {
	/// Wraps this CargoEntryRow row as one canonical Container row.
	pub fn As_Container(&self) -> CargoEntryRowContainer {
		CargoEntryRowContainer::From_Body(
			format!("ManifestCargoEntryRow:{}", self.Name),
			self.clone(),
		)
	}
}
