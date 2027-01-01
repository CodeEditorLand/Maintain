//! # Receipt::Observed: one observed file
//!
//! ## Contract
//!
//! - `ReceiptObserved`: one observed file: `ID` (serde `ID`) and `Digest`.
//! - `MUST` keep the persisted key spelling `ID` (mechanism: `#[serde(rename =
//!   "ID")]`).
//!
//! ## Limits
//!
//! - A plain data shape; `Write::Fn` and `Observe::Fn` sort by `ID`.

/// One observed file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiptObserved {

	/// The tree-relative path; the persisted receipt key keeps the `ID`
	/// spelling.
	#[serde(rename = "ID")]
	pub ID: String,

	/// The SHA-256 digest of the file's bytes.
	pub Digest: String,
}

/// Validates one observed file: ID and Digest are required.
pub fn Validate_Observed(Body: &ReceiptObserved) -> Result<(), String> {

	if Body.ID.trim().is_empty() || Body.Digest.trim().is_empty() {
		return Err(format!(
			"receipt observed `{}`: ID and Digest are required",

			Body.ID
		));
	}

	Ok(())
}

// Canonical receipt-observed Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ObservedKind,

	"ReceiptObserved",

	ReceiptObserved,

	Columns = ["ID", "Digest"],

	Validate = Validate_Observed
);

/// Canonical Container row for one observed file.
pub type ObservedContainer = Carrier::Row<ObservedKind>;

impl ReceiptObserved {

	/// Wraps this observed file as one canonical Container row.
	pub fn As_Container(&self) -> ObservedContainer {
		ObservedContainer::From_Body(
			format!("ReceiptObserved:{}", self.ID),

			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
