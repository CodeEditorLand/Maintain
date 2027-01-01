//! # Reconcile::Fn: compare a plan with a receipt
//!
//! ## Contract
//!
//! - `Fn(PlanPath, ReceiptPath) -> Result<Delta::ReconcileDelta,
//!   Fault::ReconcileFaultEnum>`: compares the plan's selection with the
//!   receipt's observation; `Missing` is selected but not observed, `Extra` is
//!   observed but not selected, `Changed` is selected and observed with a
//!   different non-empty digest.
//! - `MUST NOT` treat an empty expected digest as a match or a change
//!   (mechanism: `!Digest.is_empty()` guard).
//! - Refuses a receipt whose `Variant` differs from the plan's (mechanism:
//!   `Fault::ReconcileFaultEnum::Variant`), and an unreadable plan or receipt
//!   (mechanism: `Fault::ReconcileFaultEnum::Plan` /
//!   `Fault::ReconcileFaultEnum::Receipt`).
//!
//! ## Limits
//!
//! - Does not sort `Missing`, `Extra` or `Changed` beyond map iteration order.
//! - Does not read files other than the plan and the receipt.

/// Compare a plan with a receipt.
///
/// # Errors
///
/// Returns `Fault::ReconcileFaultEnum::Plan` when the plan cannot be checked,
/// `Fault::ReconcileFaultEnum::Receipt` when the receipt cannot be shown, and
/// `Fault::ReconcileFaultEnum::Variant` when the variants differ.
pub fn Fn(
	PlanPath: &Path,

	ReceiptPath: &Path,
) -> Result<Delta::ReconcileDelta, Fault::ReconcileFaultEnum> {
	let Plan = Plan::Check::Fn(PlanPath)
		.map_err(|Each| Fault::ReconcileFaultEnum::Plan(format!("{Each}")))?;

	let Receipt = Receipt::Show::Fn(ReceiptPath).map_err(|Each| {
		Fault::ReconcileFaultEnum::Receipt(format!("{Each}"))
	})?;

	if Plan.Variant != Receipt.Variant {
		return Err(Fault::ReconcileFaultEnum::Variant(format!(
			"plan is `{}`, receipt is `{}`",
			Plan.Variant, Receipt.Variant
		)));
	}

	let Expected: BBTreeMap<&str, &str> = Plan
		.Selection
		.iter()
		.map(|Each| (Each.ID.as_str(), Each.Digest.as_str()))
		.collect();

	let Observed: BBTreeMap<&str, &str> = Receipt
		.Observed
		.iter()
		.map(|Each| (Each.ID.as_str(), Each.Digest.as_str()))
		.collect();

	let mut Delta = Delta::ReconcileDelta::default();

	for (ID, Digest) in &Expected {
		match Observed.get(ID) {
			None => Delta.Missing.push((*ID).to_string()),

			Some(Found) => {
				// An empty expectation is not a match and not a violation.
				if !Digest.is_empty() && Digest != Found {
					Delta.Changed.push((*ID).to_string());
				}
			},
		}
	}

	for ID in Observed.keys() {
		if !Expected.contains_key(ID) {
			Delta.Extra.push((*ID).to_string());
		}
	}

	Ok(Delta)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Plan;
use ::Receipt;

use super::{Delta, Fault};
