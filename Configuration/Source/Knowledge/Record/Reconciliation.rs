//! # Knowledge::Record::Reconciliation: what an Export no longer matches
//!
//! ## What this is
//!
//! The result of comparing a Plan's operations with an Export's receipts: how
//! many of each, which operations have no receipt, and which receipts name an
//! operation the Plan no longer carries.
//!
//! ## Why it exists
//!
//! A receipt proves an attempt happened. It does not prove the attempt still
//! describes the current Plan: the Plan may have been regenerated, or the
//! Export may be from an earlier construction. The difference is the evidence
//! that a build is stale, and it must be stated rather than inferred.
//!
//! ## What it refuses
//!
//! - A timestamp comparison: freshness is identity, not clock.
//! - A silent zero: an empty Plan is reported as empty, not as reconciled.

use serde::{Deserialize, Serialize};

/// One Plan-versus-Export comparison.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// The Plan that was read.
	pub Plan:String,

	/// The Export that was read.
	pub Export:String,

	/// The projection both sides must name; the Plan's own identity.
	pub Projection:String,

	/// How many operation records the Plan holds.
	pub Operation:u32,

	/// How many receipts the Export holds.
	pub Receipt:u32,

	/// Plan operations with no receipt that reports success.
	pub Missing:Vec<String>,

	/// Receipts naming an operation the Plan does not carry.
	pub Stale:Vec<String>,

	/// Receipts whose status is neither `Generated` nor `Unchanged` **and**
	/// whose operation has no successful attempt: the operation is
	/// unsatisfied.
	pub Failed:Vec<String>,

	/// Failed attempts whose operation later succeeded. History, not a
	/// construction defect: the selected attempt satisfies the operation.
	pub Superseded:Vec<String>,

	/// Receipts naming a different projection than the Plan's. They never
	/// satisfy an operation here.
	pub Foreign:Vec<String>,

	/// Receipts naming the projection family without a generation. They are
	/// v1 evidence: reported, never trusted.
	pub Legacy:Vec<String>,

	/// Receipts whose artifact bytes no longer hash to the recorded attempt.
	pub Drifted:Vec<String>,

	/// Receipts whose artifact could not be read, so neither correctness nor
	/// drift was established.
	pub Unverified:Vec<String>,
}
