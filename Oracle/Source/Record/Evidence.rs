//! # Oracle::Record::Evidence: a declaration's position in a pinned source
//!
//! ## Contract
//!
//! - `RecordEvidence`: a declaration's position in a pinned source, and the
//!   digest of its bytes.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Record`; the parent module owns the shared contract.

/// A declaration's position in a pinned source, and the digest of its bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RecordEvidence {
	/// The source revision the bytes belong to.
	pub Revision: String,

	/// The source path, relative to the source origin.
	pub Path: String,

	/// SHA-256 of the whole source file.
	#[serde(rename = "SourceSHA256")]
	pub SourceSHA256: String,

	/// Start byte offset of the declaration span.
	pub StartByte: u32,

	/// End byte offset (exclusive) of the declaration span.
	pub EndByte: u32,

	/// One-based start line of the span.
	pub StartLine: u32,

	/// One-based end line of the span.
	pub EndLine: u32,

	/// SHA-256 of the exact bytes in the span.
	#[serde(rename = "SpanSHA256")]
	pub SpanSHA256: String,
}

/// Validates one RecordEvidence row: Path is required.
pub fn Validate_RecordEvidence(Body: &RecordEvidence) -> Result<(), String> {
	if Body.Path.trim().is_empty() {
		return Err(String::from("OracleRecordEvidence: Path is required"));
	}

	Ok(())
}

// Canonical OracleRecordEvidence Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordEvidenceKind,
	"OracleRecordEvidence",
	RecordEvidence,
	Columns = [
		"Revision",
		"Path",
		"SourceSHA256",
		"StartByte",
		"EndByte",
		"StartLine",
		"EndLine",
		"SpanSHA256"
	],
	Validate = Validate_RecordEvidence
);

/// Canonical Container row for one RecordEvidence.
pub type RecordEvidenceContainer = Carrier::Row<RecordEvidenceKind>;

impl RecordEvidence {
	/// Wraps this RecordEvidence row as one canonical Container row.
	pub fn As_Container(&self) -> RecordEvidenceContainer {
		RecordEvidenceContainer::From_Body(
			format!("OracleRecordEvidence:{}", self.Path),
			self.clone(),
		)
	}
}

use serde::Serialize;
