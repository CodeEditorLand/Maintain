//! # Oracle::Scan::Skip: a file a corpus scan did not report
//!
//! ## Contract
//!
//! - `ScanSkip`: a file a corpus scan did not report.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Scan`; the parent module owns the shared contract.

/// A file a corpus scan did not report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanSkip {
	/// The path the source named.
	pub Path: String,

	/// Why the file was not reported.
	pub Reason: String,
}

/// Validates one ScanSkip row: Path is required.
pub fn Validate_ScanSkip(Body: &ScanSkip) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("OracleScanSkip: Path is required"));
	}

	Ok(())
}

// Canonical OracleScanSkip Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ScanSkipKind,
	"OracleScanSkip",
	ScanSkip,
	Columns = ["Path", "Reason"],
	Validate = Validate_ScanSkip
);

/// Canonical Container row for one ScanSkip.
pub type ScanSkipContainer = Carrier::Row<ScanSkipKind>;

impl ScanSkip {
	/// Wraps this ScanSkip row as one canonical Container row.
	pub fn As_Container(&self) -> ScanSkipContainer {
		ScanSkipContainer::From_Body(
			format!("OracleScanSkip:{}", self.Path),
			self.clone(),
		)
	}
}

use serde::Serialize;
