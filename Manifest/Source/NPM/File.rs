//! # Manifest::NPM::File: a `package.json` as text and as parsed data
//!
//! ## Contract
//!
//! - `NPMFileRow`: one `package.json` with `Path`, the original `Text` and the
//!   parsed strict-JSON `Data`.
//! - `MUST` keep `Text` so a write can prove whether the serialised result
//!   differs.
//! - `Data` is a generic `serde_json::Value`, so unknown keys survive a round
//!   trip.
//!
//! ## Limits
//!
//! - Does not know which blocks are dependency blocks; that vocabulary belongs
//!   to `Entry`.
//! - Does not parse JSON5; `Manifest::NPM::Fn` refuses it as `None`.
//!
//! Because: a write that produces identical text must not touch the disk.

/// A `package.json` as text and as parsed data.
#[derive(Debug, Clone)]
pub struct NPMFileRow {
	/// The absolute path of the file.
	pub Path: PathBuf,

	/// The text the file held when it was read.
	pub Text: String,

	/// The parsed document, which a write replaces wholesale.
	pub Data: serde_json::Value,
}

/// Validates one NPMFileRow row: Text is required.
pub fn Validate_NPMFileRow(Body: &NPMFileRow) -> Result<(), String> {
	if Body.Text.trim().is_empty() {
		return Err(String::from("ManifestNPMFileRow: Text is required"));
	}

	Ok(())
}

// Canonical ManifestNPMFileRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	NPMFileRowKind,
	"ManifestNPMFileRow",
	NPMFileRow,
	Columns = ["Path", "Text", "Data"],
	Validate = Validate_NPMFileRow
);

/// Canonical Container row for one NPMFileRow.
pub type NPMFileRowContainer = Carrier::Row<NPMFileRowKind>;

impl NPMFileRow {
	/// Wraps this NPMFileRow row as one canonical Container row.
	pub fn As_Container(&self) -> NPMFileRowContainer {
		NPMFileRowContainer::From_Body(
			format!("ManifestNPMFileRow:{}", self.Text),
			self.clone(),
		)
	}
}

use std::path::PathBuf;
