//! # Oracle::Scan::Import: one imported module and the names taken from it
//!
//! ## Contract
//!
//! - `ScanImport`: one imported module and the names taken from it.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Scan`; the parent module owns the shared contract.

/// One imported module and the names taken from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanImport {
	/// The module specifier string.
	pub Specifier: String,

	/// The imported names; defaults are `default:<name>` and namespaces
	/// `*:<name>`.
	pub Names: Vec<String>,

	/// Whether the import is type-only.
	pub TypeOnly: bool,
}

/// Validates one ScanImport row: Specifier is required.
pub fn Validate_ScanImport(Body: &ScanImport) -> Result<(), String> {
	if Body.Specifier.trim().is_empty() {
		return Err(String::from("OracleScanImport: Specifier is required"));
	}

	Ok(())
}

// Canonical OracleScanImport Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ScanImportKind,
	"OracleScanImport",
	ScanImport,
	Columns = ["Specifier", "Names", "TypeOnly"],
	Validate = Validate_ScanImport
);

/// Canonical Container row for one ScanImport.
pub type ScanImportContainer = Carrier::Row<ScanImportKind>;

impl ScanImport {
	/// Wraps this ScanImport row as one canonical Container row.
	pub fn As_Container(&self) -> ScanImportContainer {
		ScanImportContainer::From_Body(
			format!("OracleScanImport:{}", self.Specifier),
			self.clone(),
		)
	}
}

use serde::Serialize;
