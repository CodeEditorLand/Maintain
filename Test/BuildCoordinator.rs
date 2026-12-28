//! # LibraryMaintain::Test::BuildCoordinator: opt-in build-stage session behavior
//!
//! ## Contract
//!
//! - `Coordinator_Runs_Ordered_Plan_With_Typed_Report_And_Snapshot`: a session
//!   over a deterministic fake stage runner runs a read-only plan (`Facts ->
//!   Verify`) through `Handle::Run_Checked`, records the invocation order,
//!   asserts every stage completed with its detail, the typed `Report` and
//!   `Snapshot` (`Active`, `Last`, counters, ledger) agree, and the read-only
//!   facts guard is entered on the blocking worker thread only.
//! - `Coordinator_Check_Mode_Refuses_Writing_Plan`: `Run_Checked` refuses a
//!   plan containing a writing stage (`Build`) before admission, with the typed
//!   `Error_Kind::Not_Read_Only`, no runner call and `Rejected == 1`.
//! - `Stage_Kind_From_Hook_And_Read_Only_Classification`: the eight export
//!   hooks map to their typed kinds; unknown hooks are `None`; only
//!   `Resolve`/`Facts`/`Derive`/`Verify`/`Size` are read-only.
//! - Ordering, single-flight/busy, stage failure/skip, cancel, timeout, stale
//!   generation, shutdown and the empty plan are pinned as unit tests inside
//!   `Build/Coordinator.rs` with a condvar release gate (no wall-clock sleeps).
//! - `MUST` stay read-only: every test uses a fake in-process runner and writes
//!   no repository artifact.
//!
//! ## Limits
//!
//! - These tests need the opt-in `Reactor` Cargo feature; the test target
//!   declares `required-features = ["Reactor"]`.
//! - The real export and legacy wiring (`Run_Export`, `Run_Legacy`) is not
//!   executed here because it spawns real builds; it is exercised by the gated
//!   live smoke after builds resume.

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

use std::sync::{Arc, Mutex};

use LibraryMaintain::Build::Coordinator::{
	Error_Kind,
	Event,
	Options,
	Plan,
	Record_Kind,
	Record_Scope,
	Run_Mode,
	Run_Outcome,
	Runner,
	Stage_Kind,
	Stage_Spec,
	Stage_State,
	Start,
};

fn Read_Only_Plan() -> Plan {
	Plan::New(vec![
		Stage_Spec::New(Stage_Kind::Facts, "facts"),
		Stage_Spec::New(Stage_Kind::Verify, "verify"),
	])
}

#[tokio::test]
async fn Coordinator_Runs_Ordered_Plan_With_Typed_Report_And_Snapshot() {

	let Seen:Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

	let Seen_Runner = Arc::clone(&Seen);

	let Runner:Runner = Arc::new(
		move |Invocation:&LibraryMaintain::Build::Coordinator::Invocation| {
			Seen_Runner.lock().unwrap_or_else(|Each| Each.into_inner()).push(
				format!("{}:{}", Invocation.Index, Invocation.Stage.Name),
			);

			if Invocation.Mode == Run_Mode::Check
				&& !LibraryMaintain::Facts::Read_Only::Active()

			{
				return Err(String::from(
					"check stage ran without the read-only facts guard",
				));
			}

			Ok(format!("done {}", Invocation.Stage.Name))
		},
	);

	let Events:Arc<Mutex<Vec<Event>>> = Arc::new(Mutex::new(Vec::new()));

	let Sink_Events = Arc::clone(&Events);

	let Handle = Start(Options::default(), Runner, move |Each| {
		Sink_Events.lock().unwrap_or_else(|Each| Each.into_inner()).push(Each);
	});

	let mut Receiver = Handle.Subscribe();

	let Initial = Handle.Snapshot();

	assert_eq!(Initial.Generation, 0);

	assert!(Initial.Active.is_none());

	assert!(Initial.Last.is_none());

	let Report = Handle
		.Run_Checked(&Read_Only_Plan())
		.await
		.expect("read-only check plan completes");

	assert_eq!(Report.Outcome, Run_Outcome::Completed);

	assert_eq!(Report.Generation, 0);

	assert_eq!(Report.Stages.len(), 2);

	assert_eq!(Report.Stages[0].Index, 0);

	assert_eq!(Report.Stages[0].Kind, Stage_Kind::Facts);

	assert_eq!(Report.Stages[0].Name, "facts");

	assert_eq!(Report.Stages[0].State, Stage_State::Completed);

	assert_eq!(Report.Stages[0].Detail.as_deref(), Some("done facts"));

	assert!(Report.Stages[0].Op.is_some());

	assert_eq!(Report.Stages[1].Index, 1);

	assert_eq!(Report.Stages[1].Kind, Stage_Kind::Verify);

	assert_eq!(Report.Stages[1].State, Stage_State::Completed);

	assert_eq!(Report.Stages[1].Detail.as_deref(), Some("done verify"));

	assert_eq!(
		*Seen.lock().unwrap_or_else(|Each| Each.into_inner()),
		vec![String::from("0:facts"), String::from("1:verify")]
	);

	// The guard is thread-local to the blocking worker; the caller's thread is
	// not left read-only.
	assert!(!LibraryMaintain::Facts::Read_Only::Active());

	let View = Handle.Snapshot();

	assert!(View.Active.is_none());

	let Last = View.Last.expect("last run view");

	assert_eq!(Last.Outcome, Run_Outcome::Completed);

	assert_eq!(Last.Run, Report.Run);

	assert_eq!(Last.Stages, Report.Stages);

	assert_eq!(View.Counters.Runs_Submitted, 1);

	assert_eq!(View.Counters.Runs_Completed, 1);

	assert_eq!(View.Counters.Runs_Failed, 0);

	assert_eq!(View.Counters.Runs_Cancelled, 0);

	assert_eq!(View.Counters.Stages_Started, 2);

	assert_eq!(View.Counters.Stages_Completed, 2);

	assert_eq!(View.Counters.Stages_Skipped, 0);

	assert_eq!(View.Counters.Rejected, 0);

	assert_eq!(View.Counters.Stale, 0);

	assert_eq!(
		View.Ledger
			.iter()
			.filter(|Each| {
				Each.Scope == Record_Scope::Stage
					&& Each.Outcome == Record_Kind::Completed
			})
			.count(),

		2
	);

	assert!(View.Ledger.iter().any(|Each| {
		Each.Scope == Record_Scope::Run
			&& Each.Outcome == Record_Kind::Completed
	}));

	assert!(View.Ledger.iter().all(|Each| Each.Generation == 0));

	let Borrowed = Receiver.borrow_and_update();

	let Newest = Arc::clone(&Borrowed);

	assert_eq!(Newest.Counters.Runs_Completed, 1);

	assert!(Newest.Last.is_some());

	let Kinds:Vec<&'static str> = Events
		.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.iter()
		.map(|Each| {
			match Each {
				Event::Run_Started { .. } => "run-started",

				Event::Stage_Started { .. } => "stage-started",

				Event::Stage_Settled { .. } => "stage-settled",

				Event::Run_Settled { .. } => "run-settled",

				Event::Coalesced { .. } => "coalesced",

				Event::Rejected { .. } => "rejected",

				Event::Stale { .. } => "stale",

				Event::Invalidated { .. } => "invalidated",

				Event::Shutdown { .. } => "shutdown",
			}
		})
		.collect();

	assert_eq!(
		Kinds,

		vec![
			"run-started",

			"stage-started",

			"stage-settled",

			"stage-started",

			"stage-settled",

			"run-settled",
		]
	);
}

#[tokio::test]
async fn Coordinator_Check_Mode_Refuses_Writing_Plan() {

	let Calls:Arc<Mutex<usize>> = Arc::new(Mutex::new(0));

	let Calls_Runner = Arc::clone(&Calls);

	let Runner:Runner =
		Arc::new(move |_:&LibraryMaintain::Build::Coordinator::Invocation| {
			*Calls_Runner.lock().unwrap_or_else(|Each| Each.into_inner()) += 1;

			Ok(String::from("should not run"))
		});

	let Handle = Start(Options::default(), Runner, |_| {});

	let Writing = Plan::New(vec![
		Stage_Spec::New(Stage_Kind::Resolve, "resolve"),

		Stage_Spec::New(Stage_Kind::Build, "build"),
	]);

	let Error = Handle
		.Run_Checked(&Writing)
		.await
		.expect_err("Check mode must refuse a writing stage");

	assert_eq!(Error.Kind, Error_Kind::Not_Read_Only);

	assert_eq!(Error.Stage, Some(Stage_Kind::Build));

	assert!(Error.Message.contains("build"), "{}", Error.Message);

	assert_eq!(*Calls.lock().unwrap_or_else(|Each| Each.into_inner()), 0);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Rejected, 1);

	assert_eq!(View.Counters.Runs_Submitted, 0);

	assert!(View.Active.is_none());

	assert!(View.Last.is_none());

	// The same plan is admitted in Build mode (the fake runner writes nothing).
	let Report = Handle
		.Run_In_Mode(Run_Mode::Build, &Writing)
		.await
		.expect("Build mode admits the plan");

	assert_eq!(Report.Outcome, Run_Outcome::Completed);

	assert_eq!(*Calls.lock().unwrap_or_else(|Each| Each.into_inner()), 2);
}

#[test]
fn Stage_Kind_From_Hook_And_Read_Only_Classification() {

	let Hooks = [
		("resolve", Stage_Kind::Resolve),

		("derive", Stage_Kind::Derive),

		("compile", Stage_Kind::Compile),

		("stage", Stage_Kind::Stage),

		("build", Stage_Kind::Build),

		("package", Stage_Kind::Package),

		("verify", Stage_Kind::Verify),

		("settle", Stage_Kind::Settle),
	];

	for (Hook, Kind) in Hooks {
		assert_eq!(Stage_Kind::From_Hook(Hook), Some(Kind.clone()));

		assert_eq!(Kind.As_Str(), Hook);
	}

	assert_eq!(Stage_Kind::From_Hook("retire"), None);

	assert_eq!(Stage_Kind::Named(String::from("custom")).As_Str(), "custom");

	assert!(Stage_Kind::Resolve.Is_Read_Only());

	assert!(Stage_Kind::Facts.Is_Read_Only());

	assert!(Stage_Kind::Derive.Is_Read_Only());

	assert!(Stage_Kind::Verify.Is_Read_Only());

	assert!(Stage_Kind::Size.Is_Read_Only());

	assert!(!Stage_Kind::Prepare.Is_Read_Only());

	assert!(!Stage_Kind::Execute.Is_Read_Only());

	assert!(!Stage_Kind::Compile.Is_Read_Only());

	assert!(!Stage_Kind::Stage.Is_Read_Only());

	assert!(!Stage_Kind::Build.Is_Read_Only());

	assert!(!Stage_Kind::Package.Is_Read_Only());

	assert!(!Stage_Kind::Settle.Is_Read_Only());

	assert!(!Stage_Kind::Named(String::from("custom")).Is_Read_Only());

	let Plan = Plan::New(vec![
		Stage_Spec::New(Stage_Kind::Resolve, "resolve"),

		Stage_Spec::New(Stage_Kind::Build, "build"),
	]);

	assert_eq!(
		Plan.First_Writing_Stage().map(|Each| Each.Kind.clone()),

		Some(Stage_Kind::Build)
	);

	assert_eq!(
		Read_Only_Plan().First_Writing_Stage().map(|Each| Each.Kind.clone()),

		None
	);
}
