//! # LibraryMaintain::Test::DerivationSession: single-owner Deriver session behavior
//!
//! ## Contract
//!
//! - `Session_Derive_And_Check_Through_Owned_Machine`: a session over an
//!   isolated `Machine::New()` resolves catalog rows by id, returns the typed
//!   `Certificate` for `Derive` and the stale-artifact list for `Check` without
//!   touching the shared machine's facts prelude.
//! - `Session_Unknown_ID_Is_A_Typed_Domain_Error`: an unregistered id settles
//!   `Failed` with a `Hosted::Derivation::Error` naming `Derivation.Session`
//!   and the unknown id; the ledger records the refusal.
//! - `Session_Zero_Timeout_Settles_TimedOut`: a zero deadline never polls the
//!   domain, replies with the deadline message and counts `Timed_Out`.
//! - Coalescing and stale-generation rejection are pinned as unit tests inside
//!   `Derivation/Session.rs`, where the queued commands are delivered in one
//!   actor batch without wall-clock sleeps.
//! - `MUST` use the repository root only for read-only catalog rows that
//!   already run in `Test/Derivation/Machine.rs`; no test writes repository
//!   artifacts or regenerates facts.
//!
//! ## Limits
//!
//! - These tests need the opt-in `Reactor` Cargo feature; the test target
//!   declares `required-features = ["Reactor"]`.
//! - No test exercises `Rest Fact` or the shared `Facts::Prelude`; read-only
//!   `Check` behavior with the prelude is covered by the unit-level `Read_Only`
//!   guard in `Facts::Read_Only` and the `Facts` test target.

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

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use Hosted::Derivation::Machine;
use LibraryMaintain::Derivation::Session::{
	Counters,
	Event,
	Options,
	Record_Kind,
	Start_With,
};

/// The repository root, the same locator the Deriver catalog test uses.
fn Root() -> PathBuf { TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR")) }

#[tokio::test]
async fn Session_Derive_And_Check_Through_Owned_Machine() {
	let Handle =
		Start_With(Options::default(), Arc::new(Machine::New()), |_| {});

	let Certificate = Handle
		.Derive("tools.build-config", Root())
		.await
		.expect("derive tools.build-config");

	assert_eq!(Certificate.Domain, "tools.build-config");

	assert!(
		Certificate.Key.Is_Canonical(),
		"certificate key must be canonical"
	);

	assert!(
		Handle
			.Check("tools.build-config", Root())
			.await
			.expect("check tools.build-config")
			.is_empty(),
		"validator-row domain emits no artifacts"
	);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Completed, 2);

	assert_eq!(View.Counters.Failed, 0);

	assert_eq!(View.In_Flight, 0);

	assert_eq!(View.Ledger.len(), 2);

	assert!(
		View.Ledger.iter().all(|Each| Each.Outcome == Record_Kind::Completed)
	);
}

#[tokio::test]
async fn Session_Unknown_ID_Is_A_Typed_Domain_Error() {
	let Handle =
		Start_With(Options::default(), Arc::new(Machine::New()), |_| {});

	let Error = Handle
		.Derive("Maintain.DoesNotExist", Root())
		.await
		.expect_err("unknown id must refuse");

	assert_eq!(Error.Domain, "Derivation.Session");

	assert!(
		Error.Message.contains("unknown derivation id"),
		"{}",
		Error.Message
	);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Failed, 1);

	assert_eq!(View.Counters.Completed, 0);

	assert_eq!(View.Ledger.len(), 1);

	assert_eq!(View.Ledger[0].Outcome, Record_Kind::Failed);

	assert!(
		View.Ledger[0]
			.Message
			.as_deref()
			.is_some_and(|Each| Each.contains("unknown derivation id"))
	);
}

#[tokio::test]
async fn Session_Zero_Timeout_Settles_TimedOut() {
	let Handle = Start_With(
		Options { Timeout: Duration::ZERO, ..Options::default() },
		Arc::new(Machine::New()),
		|_| {},
	);

	let Error = Handle
		.Derive("tools.build-config", Root())
		.await
		.expect_err("zero timeout must settle TimedOut");

	assert_eq!(Error.Domain, "Derivation.Session");

	assert!(
		Error.Message.contains("deadline"),
		"unexpected message: {}",
		Error.Message
	);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Timed_Out, 1);

	assert_eq!(View.Counters.Completed, 0);

	assert_eq!(View.Ledger.len(), 1);

	assert_eq!(View.Ledger[0].Outcome, Record_Kind::Timed_Out);

	assert_eq!(
		View.Counters,
		Counters { Submitted: 1, Timed_Out: 1, ..Counters::default() }
	);
}

#[tokio::test]
async fn Session_Overload_Is_Refused_And_Recovers_Without_A_Rejected_Ledger_Row()
 {
	let (Events, mut Seen) = tokio::sync::mpsc::unbounded_channel();

	let Handle = Start_With(
		Options {
			Max_In_Flight: 1,
			Timeout: Duration::from_secs(30),
			..Options::default()
		},
		Arc::new(Machine::New()),
		move |Each| {
			let _ = Events.send(Each);
		},
	);

	// Distinct flight keys (Derive vs Check) with one permit: the first is
	// admitted and the second is refused without waiting or running its work.
	let (Derived, Refused) = tokio::join!(
		Handle.Derive("tools.build-config", Root()),
		Handle.Check("tools.build-config", Root()),
	);

	Derived.expect("first derive is admitted");

	let Refused = Refused.expect_err("overload must be refused");

	assert_eq!(Refused.Domain, "Derivation.Session");

	assert!(Refused.Message.contains("at capacity"), "{}", Refused.Message);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Submitted, 1);

	assert_eq!(View.Counters.Rejected, 1);

	assert_eq!(View.Counters.Completed, 1);

	assert_eq!(View.Ledger.len(), 1);

	assert!(
		View.Ledger.iter().all(|Each| Each.Outcome == Record_Kind::Completed)
	);

	let mut Rejected = 0;

	while let Ok(Each) = Seen.try_recv() {
		if matches!(Each, Event::Rejected { .. }) {
			Rejected += 1;
		}
	}

	assert_eq!(Rejected, 1);

	// The permit is returned once the first operation settles.
	Handle.Check("tools.build-config", Root()).await.expect("permit recovered");

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Submitted, 2);

	assert_eq!(View.Counters.Completed, 2);

	assert_eq!(View.Counters.Rejected, 1);

	assert_eq!(View.Ledger.len(), 2);
}
