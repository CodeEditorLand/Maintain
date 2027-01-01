//! # Receipt::RecordReceipt: one observation of one tree
//!
//! ## Contract
//!
//! - `ReceiptReceipt`: one observation of one tree: `Schema`, `Subject`, `Variant`,
//!   `Observed` and `Verdict`.
//!
//! ## Limits
//!
//! - A plain data shape; `Write::Fn`, `Observe::Fn` and `Show::Fn` own its
//!   persistence.

/// One observation of one tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiptReceipt {

	/// The schema identifier, `Land.Receipt/0`.
	pub Schema: String,

	/// The tree or subject the receipt names.
	pub Subject: String,

	/// The product variant the observation belongs to.
	pub Variant: String,

	/// Every observed file, sorted by `ID`.
	pub Observed: Vec<Observed::ReceiptObserved>,

	/// The verdict passed by the caller, or `observed` for a services
	/// receipt.
	pub Verdict: String,
}

/// Validates one observation receipt: schema, subject, variant, verdict and
/// ordered unique observed keys.
pub fn Validate_Receipt(Body: &ReceiptReceipt) -> Result<(), String> {

	if Body.Schema.trim().is_empty()

		|| Body.Subject.trim().is_empty()

		|| Body.Variant.trim().is_empty()

		|| Body.Verdict.trim().is_empty()

	{
		return Err(String::from(
			"receipt: Schema, Subject, Variant and Verdict are required",
		));
	}

	for Window in Body.Observed.windows(2) {
		if Window[0].ID >= Window[1].ID {
			return Err(format!(
				"receipt: Observed must be ordered by unique ID at `{}`",

				Window[1].ID
			));
		}
	}

	Ok(())
}

// Canonical receipt Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ReceiptKind,

	"Receipt",

	ReceiptReceipt,

	Columns = ["Schema", "Subject", "Variant", "Observed", "Verdict"],

	Validate = Validate_Receipt
);

/// Canonical Container row for one observation receipt.
pub type ReceiptContainer = Carrier::Row<ReceiptKind>;

impl ReceiptReceipt {

	/// Wraps this receipt as one canonical Container row.
	pub fn As_Container(&self) -> ReceiptContainer {
		ReceiptContainer::From_Body(
			format!("Receipt:{}", self.Subject),

			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use super::Observed;
