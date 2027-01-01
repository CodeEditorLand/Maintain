//! # DeriveDiscard::Discard::Project::Record: one intentional null acknowledgement
//!
//! ## Contract
//!
//! - `ProjectRecordRow`: one
//!   `Discard::Ack::Fn(Reason::DiscardReasonRow::New("..."))` call site, the
//!   literal reason text and the repository-relative file it was written in.
//! - `MUST` carry the file locator so a row can be traced to its call site
//!   (mechanism: `File` field).
//!
//! ## Limits
//!
//! - Does not prove the handler returns `null` at runtime; the row records the
//!   syntactic acknowledgement call site only.

/// One intentional null acknowledgement call site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRecordRow {
	/// The reason literal text passed to `Reason::New`.
	pub Reason: String,

	/// The source file path relative to the Land root.
	pub File: String,
}

/// Validates one ProjectRecordRow row: Reason is required.
pub fn Validate_ProjectRecordRow(
	Body: &ProjectRecordRow,
) -> Result<(), String> {
	if Body.Reason.trim().is_empty() {
		return Err(String::from(
			"DeriveDiscardProjectRecordRow: Reason is required",
		));
	}

	Ok(())
}

// Canonical DeriveDiscardProjectRecordRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectRecordRowKind,
	"DeriveDiscardProjectRecordRow",
	ProjectRecordRow,
	Columns = ["Reason", "File"],
	Validate = Validate_ProjectRecordRow
);

/// Canonical Container row for one ProjectRecordRow.
pub type ProjectRecordRowContainer = Carrier::Row<ProjectRecordRowKind>;

impl ProjectRecordRow {
	/// Wraps this ProjectRecordRow row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectRecordRowContainer {
		ProjectRecordRowContainer::From_Body(
			format!("DeriveDiscardProjectRecordRow:{}", self.Reason),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
