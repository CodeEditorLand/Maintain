//! # Build::Coordinator::Test::Runs_Stages_In_Order_And_Publishes_Progress: runs stages in order and publishes progress

#[tokio::test]
async fn Fn() {
	let Gate = Gate::New();

	let Held = Arc::clone(&Gate);

	let Seen: Arc<Std_Mutex<Vec<String>>> =
		Arc::new(Std_Mutex::new(Vec::new()));

	let Seen_Runner = Arc::clone(&Seen);

	let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
		Seen_Runner.lock().unwrap_or_else(|Each| Each.into_inner()).push(
			format!("{}:{}", Invocation.Index, Invocation.Stage.Name),
		);

		if Invocation.Stage.Kind == Stage_Kind::Compile {
			Held.Wait();
		}

		Ok(format!("done {}", Invocation.Stage.Name))
	});

	let Events: Arc<Std_Mutex<Vec<Event>>> =
		Arc::new(Std_Mutex::new(Vec::new()));

	let Sink_Events = Arc::clone(&Events);

	let Handle = Start(Options::default(), Runner, move |Each| {
		Sink_Events
			.lock()
			.unwrap_or_else(|Each| Each.into_inner())
			.push(Each);
	});

	let Plan = Plan_Of(&[
		(Stage_Kind::Resolve, "resolve"),
		(Stage_Kind::Compile, "compile"),
		(Stage_Kind::Package, "package"),
	]);

	let Waiter_Handle = Handle.clone();

	let Waiter_Plan = Plan.clone();

	let Waiter =
		tokio::spawn(async move { Waiter_Handle.Run(&Waiter_Plan).await });

	for _ in 0..2000 {
		let Ready = Handle.Snapshot().Active.as_ref().is_some_and(|Run| {
			Run.Current == Some(1)
				&& Run.Stages[1].State == Stage_State::Running
		});

		if Ready {
			break;
		}

		tokio::task::yield_now().await;
	}

	let View = Handle.Snapshot();

	let Active = View.Active.expect("a run must be active");

	assert_eq!(Active.Stages.len(), 3);

	assert_eq!(Active.Stages[0].State, Stage_State::Completed);

	assert_eq!(Active.Stages[0].Detail.as_deref(), Some("done resolve"));

	assert!(Active.Stages[0].Op.is_some());

	assert_eq!(Active.Stages[1].State, Stage_State::Running);

	assert_eq!(Active.Stages[2].State, Stage_State::Pending);

	assert_eq!(Active.Current, Some(1));

	assert_eq!(View.Counters.Stages_Started, 2);

	assert_eq!(View.Counters.Stages_Completed, 1);

	Gate.Release();

	let Report = Waiter.await.expect("join").expect("run must complete");

	assert_eq!(Report.Outcome, Run_Outcome::Completed);

	assert_eq!(Report.Stages.len(), 3);

	assert!(
		Report
			.Stages
			.iter()
			.all(|Each| Each.State == Stage_State::Completed)
	);

	assert_eq!(
		*Seen.lock().unwrap_or_else(|Each| Each.into_inner()),
		vec![
			String::from("0:resolve"),
			String::from("1:compile"),
			String::from("2:package"),
		]
	);

	let View = Handle.Snapshot();

	assert!(View.Active.is_none());

	let Last = View.Last.expect("last run view");

	assert_eq!(Last.Outcome, Run_Outcome::Completed);

	assert_eq!(Last.Run, Report.Run);

	assert_eq!(View.Counters.Runs_Submitted, 1);

	assert_eq!(View.Counters.Runs_Completed, 1);

	assert_eq!(View.Counters.Runs_Failed, 0);

	assert_eq!(View.Counters.Stages_Started, 3);

	assert_eq!(View.Counters.Stages_Completed, 3);

	let Ledger = &View.Ledger;

	assert_eq!(
		Ledger
			.iter()
			.filter(|Each| {
				Each.Scope == Record_Scope::Stage
					&& Each.Outcome == Record_Kind::Completed
			})
			.count(),
		3
	);

	assert!(Ledger.iter().any(|Each| {
		Each.Scope == Record_Scope::Run
			&& Each.Outcome == Record_Kind::Completed
	}));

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
			"stage-started",
			"stage-settled",
			"run-settled",
		]
	);
}

use std::sync::{Arc, Mutex as Std_Mutex};

use super::{Gate::Struct as Gate, Plan_Of::Fn as Plan_Of};

use crate::Build::Coordinator::{
    Entry::Start::Fn as Start,
    Outcome::{Error::Struct as Run_Error, Report::Struct as Report},
    Plan::{
        Invocation::Struct as Invocation,
        Runner::Type as Runner,
        Stage_Spec::Struct as Stage_Spec,
        Struct as Plan,
    },
    Protocol::{Command::Enum as Command, Event::Enum as Event},
    View::{Options::Struct as Options, Snapshot::Struct as Snapshot},
    Vocabulary::{
        Error_Kind::Enum as Error_Kind,
        Record_Kind::Enum as Record_Kind,
        Record_Scope::Enum as Record_Scope,
        Reject_Reason::Enum as Reject_Reason,
        Run_Mode::Enum as Run_Mode,
        Run_Outcome::Enum as Run_Outcome,
        Stage_Kind::Enum as Stage_Kind,
        Stage_State::Enum as Stage_State,
    },
};
