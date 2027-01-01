//! # Derive::Registration::Project::Receipt: what the extractor could not read
//!
//! ## Contract
//!
//! - `ProjectReceiptRowType`: one extraction pass over one module: `Candidate`
//!   call sites seen, `Recognized` sites that produced a record, and
//!   `Unsupported` sites whose arguments could not be read.
//! - `MUST` keep `Unsupported` as the difference between `Candidate` and
//!   `Recognized` (mechanism: `Extract::Receipt::Fn`'s `saturating_sub`).
//! - Refuses a verdict on whether the gap matters and a per-site span: the
//!   record carries counts only (mechanism: type fields).
//!
//! ## Limits
//!
//! - Does not attribute an unread site to a file or a byte range.
//! - Does not say whether an unread registration matters.
//!
//! Because: an extractor that silently drops what it cannot understand
//! produces a graph that looks complete and is not; the counts make "no
//! registrations here" distinguishable from "I could not read these".

/// One extraction pass over one module.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectReceiptRowType {
	/// Call sites whose callee is `registerSingleton` or `services.set` on
	/// `services`.
	pub Candidate: u32,

	/// Sites that produced a record.
	pub Recognized: u32,

	/// Sites that named a registration but whose arguments could not be read.
	pub Unsupported: u32,
}

// Canonical DeriveProjectReceiptRowType Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectReceiptRowTypeKind,
	"DeriveProjectReceiptRowType",
	ProjectReceiptRowType,
	Columns = ["Candidate", "Recognized", "Unsupported"]
);

/// Canonical Container row for one ProjectReceiptRowType.
pub type ProjectReceiptRowTypeContainer =
	Carrier::Row<ProjectReceiptRowTypeKind>;

impl ProjectReceiptRowType {
	/// Wraps this ProjectReceiptRowType row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectReceiptRowTypeContainer {
		ProjectReceiptRowTypeContainer::From_Body(
			format!("DeriveProjectReceiptRowType:{}", self.Candidate),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
