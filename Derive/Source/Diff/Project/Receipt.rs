//! # Derive::Diff::Project::Receipt: what the factory pass saw and read
//!
//! ## Contract
//!
//! - `ProjectReceiptRow`: one pass over one module, counting `Candidate`
//!   factory members, `Recognized` readable members, and `Unsupported` the gap.
//! - `MUST` count at the member level: an unreadable member stays in
//!   `Candidate` and is omitted from `Recognized`.
//!
//! ## Limits
//!
//! - Does not decide whether a gap matters.
//! - Does not record a declaration count: `Candidate` is factory members, so a
//!   missing or wrapped declaration reports `0 / 0 / 0`.

/// One pass over one module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectReceiptRow {
	/// Every plain object-property member of the factory object.
	pub Candidate: u32,

	/// Members read as realizations.
	pub Recognized: u32,

	/// The gap between members seen and realizations read.
	pub Unsupported: u32,
}

// Canonical DeriveProjectReceiptRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectReceiptRowKind,
	"DeriveProjectReceiptRow",
	ProjectReceiptRow,
	Columns = ["Candidate", "Recognized", "Unsupported"]
);

/// Canonical Container row for one ProjectReceiptRow.
pub type ProjectReceiptRowContainer = Carrier::Row<ProjectReceiptRowKind>;

impl ProjectReceiptRow {
	/// Wraps this ProjectReceiptRow row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectReceiptRowContainer {
		ProjectReceiptRowContainer::From_Body(
			format!("DeriveProjectReceiptRow:{}", self.Candidate),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
