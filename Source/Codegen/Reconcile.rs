//! # Codegen::Reconcile: does the Export still describe this Plan?
//!
//! ## What this is
//!
//! The verb body around `Knowledge::Reconcile`: prints the comparison and
//! reports whether any difference was found.
//!
//! ## Why it exists
//!
//! The generator writes a Plan and an Export, and a later run may replace one
//! without the other. A build that cites a stale receipt is the failure this
//! verb exists to make visible, and it has to be one command rather than a
//! procedure someone remembers.
//!
//! ## What it refuses
//!
//! - A write: reconciliation reads; it never repairs either database.
//! - A silent pass: every missing and stale name is printed.

use std::path::Path;

use crate::Runtime::Error::Result::Type;

/// Compare the Plan and the Export, printing each difference.
pub fn Fn(LandRoot:&Path) -> Type<bool> {
	let Report = crate::Knowledge::Reconcile::Fn(LandRoot)?;

	println!(
		"reconcile	{}	{} operations	{} receipts",
		Report.Plan, Report.Operation, Report.Receipt
	);

	for Each in &Report.Missing {
		println!("reconcile\tmissing\t{Each}");
	}

	for Each in &Report.Stale {
		println!("reconcile	stale	{Each}");
	}

	for Each in &Report.Failed {
		println!("reconcile	failed	{Each}");
	}

	for Each in &Report.Superseded {
		println!("reconcile	superseded	{Each}");
	}

	Ok(!Report.Missing.is_empty()
		|| !Report.Stale.is_empty()
		|| !Report.Failed.is_empty())
}
