//! # Knowledge::Record::Reconciliation: what an Export no longer matches
//!
//! ## Contract
//!
//! - `RecordReconciliation`: one Plan-versus-Export comparison: operation and
//!   receipt counts, plus the `Missing`, `Stale`, `Failed`, `Superseded`,
//!   `Foreign`, `Legacy`, `Drifted` and `Unverified` lists.
//! - `Missing` names Plan operations with no successful receipt.
//! - `Stale` names receipts whose operation the Plan no longer carries.
//! - `Foreign` names receipts for another projection; they never satisfy an
//!   operation.
//! - `Legacy` names receipts without a generation; they are reported, never
//!   trusted.
//! - Refuses a timestamp comparison: freshness is identity, not clock
//!   (mechanism: no clock field; comparison by identity).
//!
//! ## Limits
//!
//! - Does not compute the comparison; it is the record shape only.
//! - Does not treat an empty Plan as reconciled: it is reported as empty.
//!
//! Because: a receipt proves an attempt happened, not that it still describes
//! the current Plan.

/// One Plan-versus-Export comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordReconciliation {
	/// The Plan that was read.
	pub Plan: String,

	/// The Export that was read.
	pub Export: String,

	/// The projection both sides must name; the Plan's own identity.
	pub Projection: String,

	/// How many operation records the Plan holds.
	pub Operation: u32,

	/// How many receipts the Export holds.
	pub Receipt: u32,

	/// Plan operations with no receipt that reports success.
	pub Missing: Vec<String>,

	/// Receipts naming an operation the Plan does not carry.
	pub Stale: Vec<String>,

	/// Receipts whose status is neither `Generated` nor `Unchanged` **and**
	/// whose operation has no successful attempt: the operation is
	/// unsatisfied.
	pub Failed: Vec<String>,

	/// Failed attempts whose operation later succeeded. History, not a
	/// construction defect: the selected attempt satisfies the operation.
	pub Superseded: Vec<String>,

	/// Receipts naming a different projection than the Plan's. They never
	/// satisfy an operation here.
	pub Foreign: Vec<String>,

	/// Receipts naming the projection family without a generation. They are
	/// v1 evidence: reported, never trusted.
	pub Legacy: Vec<String>,

	/// Receipts whose artifact bytes no longer hash to the recorded attempt.
	pub Drifted: Vec<String>,

	/// Receipts whose artifact could not be read, so neither correctness nor
	/// drift was established.
	pub Unverified: Vec<String>,
}

/// Validates one Type row: Plan is required.
pub fn Validate_Type(Body: &RecordReconciliation) -> Result<(), String> {
	if Body.Plan.trim().is_empty() {
		return Err(String::from("KnowledgeType: Plan is required"));
	}

	Ok(())
}

// Canonical KnowledgeType Container kind (`Body = Type`).
Carrier::Define_Container_Kind!(
	TypeKind,
	"KnowledgeType",
	RecordReconciliation,
	Columns = [
		"Plan",
		"Export",
		"Projection",
		"Operation",
		"Receipt",
		"Missing",
		"Stale",
		"Failed",
		"Superseded",
		"Foreign",
		"Legacy",
		"Drifted",
		"Unverified"
	],
	Validate = Validate_Type
);

/// Canonical Container row for one Type.
pub type TypeContainer = Carrier::Row<TypeKind>;

impl RecordReconciliation {
	/// Wraps this Type row as one canonical Container row.
	pub fn As_Container(&self) -> TypeContainer {
		TypeContainer::From_Body(
			format!("KnowledgeType:{}", self.Plan),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
