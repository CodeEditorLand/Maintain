//! # Reconcile: plan against receipt, and the difference is the work
//!
//! ## What this is
//!
//! Compares what a plan selected with what a receipt observed, and sorts the
//! difference into three kinds: selected but not observed, observed but not
//! selected, and observed with a different digest.
//!
//! ## Why it exists
//!
//! Reconcile is the last step of the loop and the first of the next one: the
//! delta it reports becomes the next requirement. Without it a plan and a
//! receipt are two documents nobody compares, and the loop has no edge back to
//! its start.
//!
//! ## What it refuses
//!
//! - An empty expected digest treated as a match: a plan that expects nothing
//!   about a subject cannot be satisfied or violated by it, so it is neither
//!   `Changed` nor silently accepted.
//! - A receipt from another variant: comparing a plan for one product against
//!   observations of another reports differences that are not defects.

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
	Plan(String),

	Receipt(String),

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
		.map(|Each| (Each.Id.as_str(), Each.Digest.as_str()))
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
