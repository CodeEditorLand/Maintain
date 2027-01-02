//! # LibraryMaintain::Test::ValidateProactor: single-owner validation session behavior
//!
//! ## Contract
//!
//! - `Proactor_MainThreadPolicy_Validator_Completes_With_Typed_Report`: a session over
//!   the production registry runner resolves one registered validator by name,
//!   returns the typed `ValidateModel::Report::Report`, records the typed
//!   verdict (`Passed` + `Counts`) in the bounded ledger and settles the
//!   counters.
//! - `Proactor_Suite_Matches_Synchronous_Run_For_MainThreadPolicy`: `Handle::Run`
//!   through the session produces the same aggregated report (name,
//!   `[<validator>]` row prefixing, row order, unknown `--Only` row) as
//!   `Validate::Run` for a cheap read-only validator (`main-thread-policy`, which reads
//!   only the authored policy store and never writes).
//! - Ordering, single-flight, cancellation/timeout/stale, lane and permit
//!   overload, the read-only facts guard and the registry-order suite are
//!   pinned as unit tests inside `Validate/Proactor.rs` with a deterministic
//!   fake runner and a condvar release gate (no wall-clock sleeps).
//! - `MUST` stay read-only: no test passes `--UpdateBaseline`, no test triggers
//!   `Rest Fact`, and no test writes repository artifacts.
//!
//! ## Limits
//!
//! - These tests need the opt-in `Reactor` Cargo feature; the test target
//!   declares `required-features = ["Reactor"]`.
//! - `main-thread-policy` reads the authored policy store, so its pass/fail
//!   verdict depends on the tree state; the tests assert the typed shape and
//!   sync/async parity, not that the tree is currently fresh.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::{Path, PathBuf};

use ::ValidateModel::Options as Validator_Options;
use LibraryMaintain::Validate::Proactor::{
	Counters,
	Options,
	Record_Kind,
	Start,
};

/// The repository root, the same locator the Deriver catalog test uses.
fn Root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

fn MainThreadPolicy_Options() -> Validator_Options::ValidateModelOptionsRow {
	Validator_Options::ValidateModelOptionsRow {
		Root: Some(Root()),
		Only: Some(vec![String::from("main-thread-policy")]),
		..Validator_Options::ValidateModelOptionsRow::default()
	}
}

#[tokio::test]
async fn Proactor_MainThreadPolicy_Validator_Completes_With_Typed_Report() {
	let Handle = Start(Options::default(), |_| {});

	let Bag = MainThreadPolicy_Options();

	let Report = Handle
		.Validator("main-thread-policy", &Bag)
		.await
		.expect("main-thread-policy validator completes through the session");

	assert_eq!(Report.Name, "main-thread-policy");

	assert!(!Report.Results.is_empty(), "main-thread-policy emits at least one row");

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Submitted, 1);

	assert_eq!(View.Counters.Completed, 1);

	assert_eq!(View.Counters.Failed, 0);

	assert_eq!(View.In_Flight, 0);

	assert_eq!(View.Ledger.len(), 1);

	assert_eq!(View.Ledger[0].Outcome, Record_Kind::Completed);

	assert_eq!(View.Ledger[0].Name, "main-thread-policy");

	assert_eq!(View.Ledger[0].Passed, Some(Report.Ok(false)));

	assert_eq!(View.Ledger[0].Counts, Some(Report.Counts()));

	assert_eq!(
		View.Counters,
		Counters { Submitted: 1, Completed: 1, ..Counters::default() }
	);
}

#[tokio::test]
async fn Proactor_Suite_Matches_Synchronous_Run_For_MainThreadPolicy() {
	let Handle = Start(Options::default(), |_| {});

	let Bag = Validator_Options::ValidateModelOptionsRow {
		Root: Some(Root()),
		Only: Some(vec![
			String::from("main-thread-policy"),
			String::from("not-a-validator"),
		]),
		..Validator_Options::ValidateModelOptionsRow::default()
	};

	let Through_Session = Handle.Run(&Bag).await;

	let Synchronous = LibraryMaintain::Validate::Run(&Bag);

	assert_eq!(Through_Session.Name, Synchronous.Name);

	assert_eq!(Through_Session.Results, Synchronous.Results);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Submitted, 1);

	assert_eq!(View.Counters.Completed, 1);

	assert_eq!(View.Counters.Failed, 0);

	assert_eq!(View.In_Flight, 0);
}
