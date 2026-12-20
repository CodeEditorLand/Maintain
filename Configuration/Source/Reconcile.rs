//! # Reconcile: plan against receipt, and the difference is the work
//!
//! ## Contract
//!
//! - `Delta { Missing, Extra, Changed }`: the three ways a receipt can differ
//!   from a plan.
//! - `Delta::Empty(&self) -> bool`: true when all three lists are empty.
//! - `Fn(PlanPath, ReceiptPath) -> Result<Delta, Fault>`: compares the plan's
//!   selection with the receipt's observation; `Missing` is selected but not
//!   observed, `Extra` is observed but not selected, `Changed` is selected and
//!   observed with a different non-empty digest.
//! - `MUST NOT` treat an empty expected digest as a match or a change
//!   (mechanism: `!Digest.is_empty()` guard in `Fn`).
//! - Refuses a receipt whose `Variant` differs from the plan's (mechanism:
//!   `Fault::Variant`), and an unreadable plan or receipt (mechanism:
//!   `Fault::Plan` / `Fault::Receipt`).
//!
//! ## Limits
//!
//! - Does not sort `Missing`, `Extra` or `Changed` beyond map iteration order.
//! - Does not read files other than the plan and the receipt.
//!
//! Because: the delta becomes the next requirement, closing the plan/receipt
//! loop.
//!
//! Cohesive mechanism: `Delta`, `Fault` and `Fn` form one reconciliation
//! operation; the difference value and the comparison that produces it stay
//! together.

use std::{fmt, path::Path};

use bbtree::unsync::BBTreeMap;

use crate::{Plan, Receipt};

/// The three ways a receipt can differ from a plan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Delta {

	/// Selected, but nothing was observed for it.
	pub Missing:Vec<String>,

	/// Observed, but the plan does not select it.
	pub Extra:Vec<String>,

	/// Selected and observed, with a different digest than expected.
	pub Changed:Vec<String>,
}

impl Delta {

	/// True when the receipt satisfies the plan.
	pub fn Empty(&self) -> bool {
		self.Missing.is_empty()

			&& self.Extra.is_empty()

			&& self.Changed.is_empty()
	}
}

/// Why a reconciliation could not be performed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {

	/// The plan could not be checked or read.
	Plan(String),

	/// The receipt could not be shown or parsed.
	Receipt(String),

	/// The plan and receipt name different variants.
	Variant(String),
}

impl fmt::Display for Fault {

	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Fault::Plan(Why) => write!(Form, "plan unusable: {Why}"),

			Fault::Receipt(Why) => write!(Form, "receipt unusable: {Why}"),

			Fault::Variant(Why) => write!(Form, "variant mismatch: {Why}"),
		}
	}
}

/// Compare a plan with a receipt.
///
/// # Errors
///
/// Returns `Fault::Plan` when the plan cannot be checked, `Fault::Receipt`
/// when the receipt cannot be shown, and `Fault::Variant` when the variants
/// differ.
pub fn Fn(PlanPath:&Path, ReceiptPath:&Path) -> Result<Delta, Fault> {

	let Plan =
		Plan::Check(PlanPath).map_err(|Each| Fault::Plan(format!("{Each}")))?;

	let Receipt = Receipt::Show(ReceiptPath)
		.map_err(|Each| Fault::Receipt(format!("{Each}")))?;

	if Plan.Variant != Receipt.Variant {
		return Err(Fault::Variant(format!(
			"plan is `{}`, receipt is `{}`",

			Plan.Variant, Receipt.Variant
		)));
	}

	let Expected:BBTreeMap<&str, &str> = Plan
		.Selection
		.iter()
		.map(|Each| (Each.ID.as_str(), Each.Digest.as_str()))
		.collect();

	let Observed:BBTreeMap<&str, &str> = Receipt
		.Observed
		.iter()
		.map(|Each| (Each.ID.as_str(), Each.Digest.as_str()))
		.collect();

	let mut Delta = Delta::default();

	for (Id, Digest) in &Expected {
		match Observed.get(Id) {
			None => Delta.Missing.push((*Id).to_string()),

			Some(Found) => {
				// An empty expectation is not a match and not a violation.
				if !Digest.is_empty() && Digest != Found {
					Delta.Changed.push((*Id).to_string());
				}
			},
		}
	}

	for Id in Observed.keys() {
		if !Expected.contains_key(Id) {
			Delta.Extra.push((*Id).to_string());
		}
	}

	Ok(Delta)
}
