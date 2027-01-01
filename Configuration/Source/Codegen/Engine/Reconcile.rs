//! # Codegen::Engine::Reconcile: does the Export still describe this Plan?
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<bool>`: compare the Plan and the Export via
//!   `Knowledge::Reconcile`, print the counts and every missing, stale, failed
//!   and superseded entry, and return whether any missing, stale or failed
//!   entry exists.
//! - `MUST` print every entry in all four lists (mechanism: one loop per list).
//! - `MUST NOT` write or repair either database (mechanism: only the read call
//!   and printing).
//! - Refuses a reconcile failure (mechanism: `Result` from
//!   `Knowledge::Reconcile::Fn`).
//!
//! ## Limits
//!
//! - Does not treat a superseded entry as a failure: superseded entries are
//!   printed but do not set the returned boolean.
//! - Does not repair a missing, stale or failed entry.
//!
//! Because: a build that cites a stale receipt is the failure this verb makes
//! visible as one command.

/// Compare the Plan and the Export, printing each difference.
///
/// # Errors
///
/// Returns the knowledge reconcile failure when either database cannot be
/// read or compared.
pub fn Fn(LandRoot:&Path) -> ErrorResultType<bool> {

	let Report = ::KnowledgeCore::Reconcile::Fn::Fn(LandRoot)?;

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

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
