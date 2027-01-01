//! # DeriveDiscard::Discard::Extract::Collector: The one selection pass over the parsed file.
//!
//! ## Contract
//!
//! - `ExtractCollector`: The one selection pass over the parsed file.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDiscard::Discard::Extract`; the parent module owns the
//!   shared contract.

/// The one selection pass over the parsed file.
#[derive(Clone)]
pub struct ExtractCollector {
	/// The repository-relative file the call sites were read from.
	pub File: String,

	/// The acknowledgements found, in source order.
	pub Found: Vec<crate::Discard::Project::Record::ProjectRecordRow>,
}

#[path = "Collector/ImplVisit.rs"]
pub mod ImplVisit;

/// Validates one ExtractCollector row: File is required.
pub fn Validate_ExtractCollector(
	Body: &ExtractCollector,
) -> Result<(), String> {
	if Body.File.trim().is_empty() {
		return Err(String::from(
			"DeriveDiscardExtractCollector: File is required",
		));
	}

	Ok(())
}

// Canonical DeriveDiscardExtractCollector Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ExtractCollectorKind,
	"DeriveDiscardExtractCollector",
	ExtractCollector,
	Columns = ["File", "Found"],
	Validate = Validate_ExtractCollector
);

/// Canonical Container row for one ExtractCollector.
pub type ExtractCollectorContainer = Carrier::Row<ExtractCollectorKind>;

impl ExtractCollector {
	/// Wraps this ExtractCollector row as one canonical Container row.
	pub fn As_Container(&self) -> ExtractCollectorContainer {
		ExtractCollectorContainer::From_Body(
			format!("DeriveDiscardExtractCollector:{}", self.File),
			self.clone(),
		)
	}
}

use crate::Discard::Project::Record;
