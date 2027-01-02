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
//!   hooks owned by `Store::Workflow::Procedure::Export_Handlers::Const` map to
//!   their typed kinds; unknown hooks are `None`; only
//!   `Resolve`/`Facts`/`Derive`/`Verify`/`Size` are read-only.
//! - `Stage_Kind_Matches_Export_Hook_And_Legacy_Order_Owners`: coordinator hook
//!   kinds cover exactly the Store-owned export hooks and resolve through
//!   `Handler_For`; legacy kinds cover exactly `Build::Order` Legacy stage ids
//!   with matching read-only flags; Export stages are the eight hooks plus
//!   Order's `extract-facts` scheduling stage; only the coordinator `Facts`
//!   label overlaps a semantic `Build::Pipeline::Stage::Enum` id, and lifecycle
//!   labels are never Order/Pipeline stage identities.
//! - Ordering, single-flight/busy, stage failure/skip, cancel, timeout, stale
//!   generation, shutdown and the empty plan are pinned as unit tests inside
//!   `Build/Coordinator/Test/` with a condvar release gate (no wall-clock sleeps).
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
	Entry::Start::Fn as Start,
	Plan::{Runner::Type as Runner, Stage_Spec::Struct as Stage_Spec, Struct as Plan},
	Protocol::Event::Enum as Event,
	View::Options::Struct as Options,
	Vocabulary::{
		Error_Kind::Enum as Error_Kind,
		Record_Kind::Enum as Record_Kind,
		Record_Scope::Enum as Record_Scope,
		Run_Mode::Enum as Run_Mode,
		Run_Outcome::Enum as Run_Outcome,
		Stage_Kind::Enum as Stage_Kind,
		Stage_State::Enum as Stage_State,
	},
};

fn Read_Only_Plan() -> Plan {
	Plan::New(vec![
		Stage_Spec::New(Stage_Kind::Facts, "facts"),
		Stage_Spec::New(Stage_Kind::Verify, "verify"),
	])
}

#[tokio::test]
async fn Coordinator_Runs_Ordered_Plan_With_Typed_Report_And_Snapshot() {
	let Seen: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

	let Seen_Runner = Arc::clone(&Seen);

	let Runner: Runner = Arc::new(
		move |Invocation: &LibraryMaintain::Build::Coordinator::Plan::Invocation::Struct| {
			Seen_Runner.lock().unwrap_or_else(|Each| Each.into_inner()).push(
				format!("{}:{}", Invocation.Index, Invocation.Stage.Name),
			);

			if Invocation.Mode == Run_Mode::Check
				&& !::Facts::Read_Only::Active()
			{
				return Err(String::from(
					"check stage ran without the read-only facts guard",
				));
			}

			Ok(format!("done {}", Invocation.Stage.Name))
		},
	);

	let Events: Arc<Mutex<Vec<Event>>> = Arc::new(Mutex::new(Vec::new()));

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
	assert!(!::Facts::Read_Only::Active());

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

	let Kinds: Vec<&'static str> = Events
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
	let Calls: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));

	let Calls_Runner = Arc::clone(&Calls);

	let Runner: Runner =
		Arc::new(move |_: &LibraryMaintain::Build::Coordinator::Plan::Invocation::Struct| {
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
	let Expected = [
		Stage_Kind::Resolve,
		Stage_Kind::Derive,
		Stage_Kind::Compile,
		Stage_Kind::Stage,
		Stage_Kind::Build,
		Stage_Kind::Package,
		Stage_Kind::Verify,
		Stage_Kind::Settle,
	];

	assert_eq!(
		Store::Workflow::Procedure::Export_Handlers::Const.len(),
		Expected.len()
	);

	for (Hook, Kind) in Store::Workflow::Procedure::Export_Handlers::Const
		.iter()
		.zip(Expected.iter())
	{
		assert_eq!(Stage_Kind::From_Hook(*Hook), Some(Kind.clone()));

		assert_eq!(Kind.As_Str(), *Hook);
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

	assert_eq!(
		Plan::New(vec![
			Stage_Spec::New(Stage_Kind::Resolve, "resolve"),
			Stage_Spec::New(Stage_Kind::Build, "build"),
		])
		.First_Writing_Stage()
		.map(|Each| Each.Kind.clone()),
		Some(Stage_Kind::Build)
	);

	assert_eq!(
		Read_Only_Plan().First_Writing_Stage().map(|Each| Each.Kind.clone()),
		None
	);
}

#[test]
fn Stage_Kind_Matches_Export_Hook_And_Legacy_Order_Owners() {
	use LibraryMaintain::Build::{
		Driver::Export::Pipeline::Handler_For,
		Order,
		Pipeline,
	};

	assert_eq!(Store::Workflow::Procedure::Export_Handlers::Const.len(), 8);

	for (Index, Name) in Store::Workflow::Procedure::Export_Handlers::Const
		.iter()
		.copied()
		.enumerate()
	{
		assert!(
			!Store::Workflow::Procedure::Export_Handlers::Const[..Index]
				.contains(&Name),
			"duplicate export hook {Name}"
		);

		assert!(
			Handler_For::Fn(Name).is_some(),
			"Handler_For must resolve export hook {Name}"
		);

		let Kind = Stage_Kind::From_Hook(Name).unwrap_or_else(|| {
			panic!("coordinator must map export hook {Name}")
		});

		assert_eq!(Kind.As_Str(), Name);
	}

	for Not_Hook in [
		"retire",
		"facts",
		"extract-facts",
		"prepare",
		"execute",
		"size",
		"custom",
	] {
		assert_eq!(
			Stage_Kind::From_Hook(Not_Hook),
			None,
			"{Not_Hook} is not an export hook"
		);
	}

	assert!(Handler_For::Fn("facts").is_none());

	assert!(Handler_For::Fn("extract-facts").is_none());

	assert!(Handler_For::Fn("retire").is_none());

	let Legacy = Order::Stages(Order::Pipeline::Legacy, None)
		.expect("legacy build order");

	let Legacy_IDs: Vec<&str> =
		Legacy.iter().map(|Each| Each.ID.as_str()).collect();

	assert_eq!(Legacy_IDs, vec!["prepare", "execute", "size", "package"]);

	for Stage in &Legacy {
		let Kind =
			Stage_Kind::From_Legacy_Stage(&Stage.ID).unwrap_or_else(|| {
				panic!(
					"legacy stage {} must map to a coordinator lifecycle kind",
					Stage.ID
				)
			});

		assert_eq!(Kind.As_Str(), Stage.ID);

		assert_eq!(
			Kind.Is_Read_Only(),
			Stage.Read_Only,
			"read-only classification must match Build::Order legacy stage {}",
			Stage.ID
		);
	}

	assert_eq!(Stage_Kind::From_Legacy_Stage("resolve"), None);

	assert_eq!(Stage_Kind::From_Legacy_Stage("facts"), None);

	assert_eq!(Stage_Kind::From_Legacy_Stage("extract-facts"), None);

	let Export = Order::Stages(Order::Pipeline::Export, None)
		.expect("export build order");

	let Export_IDs: Vec<&str> =
		Export.iter().map(|Each| Each.ID.as_str()).collect();

	for Name in
		Store::Workflow::Procedure::Export_Handlers::Const.iter().copied()
	{
		assert!(
			Export_IDs.contains(&Name),
			"export hook {Name} must be an Order Export stage"
		);

		let Kind = Stage_Kind::From_Hook(Name).expect("hook kind");

		let Stage = Export
			.iter()
			.find(|Each| Each.ID == Name)
			.expect("export stage for hook");

		assert_eq!(
			Kind.Is_Read_Only(),
			Stage.Read_Only,
			"read-only classification must match Build::Order export hook stage {Name}"
		);
	}

	let Extra: Vec<&str> = Export_IDs
		.iter()
		.copied()
		.filter(|Each| {
			!Store::Workflow::Procedure::Export_Handlers::Const.contains(Each)
		})
		.collect();

	assert_eq!(
		Extra,
		vec!["extract-facts"],
		"Order Export stages are the eight hooks plus its extract-facts scheduling stage"
	);

	assert_eq!(Stage_Kind::From_Hook("extract-facts"), None);

	let Pipeline_IDs: Vec<&str> =
		Pipeline::Stage::Enum::All().iter().map(|Each| Each.ID()).collect();

	let Typed_Kinds = [
		Stage_Kind::Resolve,
		Stage_Kind::Facts,
		Stage_Kind::Derive,
		Stage_Kind::Prepare,
		Stage_Kind::Execute,
		Stage_Kind::Compile,
		Stage_Kind::Stage,
		Stage_Kind::Build,
		Stage_Kind::Package,
		Stage_Kind::Verify,
		Stage_Kind::Settle,
		Stage_Kind::Size,
	];

	for Kind in &Typed_Kinds {
		let Label = Kind.As_Str();

		let Overlap = Pipeline_IDs.contains(&Label);

		assert_eq!(
			Overlap,
			*Kind == Stage_Kind::Facts,
			"only the coordinator Facts label may overlap a semantic Pipeline stage id: {Label}"
		);
	}

	assert_eq!(
		Pipeline::Stage::Enum::From_ID(Stage_Kind::Facts.As_Str()),
		Some(Pipeline::Stage::Enum::Facts)
	);

	assert_eq!(Pipeline::Stage::Enum::From_ID(Stage_Kind::Prepare.As_Str()), None);

	assert_eq!(Pipeline::Stage::Enum::From_ID(Stage_Kind::Build.As_Str()), None);

	let Plan = Plan::New(
		Legacy
			.iter()
			.map(|Stage| {
				Stage_Spec::New(
					Stage_Kind::From_Legacy_Stage(&Stage.ID)
						.expect("legacy kind"),
					Stage.ID.clone(),
				)
			})
			.collect(),
	);

	assert_eq!(
		Plan.Key(),
		"prepare:prepare:None|execute:execute:None|size:size:None|package:package:None"
	);
}
