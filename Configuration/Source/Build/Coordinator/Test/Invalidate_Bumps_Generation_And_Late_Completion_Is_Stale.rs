//! # Build::Coordinator::Test::Invalidate_Bumps_Generation_And_Late_Completion_Is_Stale: invalidate bumps the generation and a late completion is stale

#[tokio::test]
async fn Fn() {
	let Runner: Runner = Arc::new(|Invocation: &Invocation| {
		Ok(format!("done {}", Invocation.Stage.Name))
	});

	let Handle = Start(Options::default(), Runner, |_| {});

	let Plan = Arc::new(Plan_Of(&[
		(Stage_Kind::Resolve, "resolve"),
		(Stage_Kind::Build, "build"),
	]));

	let Key = Plan.Key();

	let (Run_Tx, Run_Rx) = oneshot::channel();

	let (Invalidate_Tx, Invalidate_Rx) = oneshot::channel();

	// Both commands are queued before the actor runs, so the actor drains
	// them in one batch: the first admits the run, the second supersedes it
	// before the blocking task can settle.
	Handle
		.Inner
		.Actor
		.try_send(Command::Run {
			Plan: Arc::clone(&Plan),
			Key,
			Mode: Run_Mode::Build,
			Reply: Run_Tx,
		})
		.expect("enqueue run");

	Handle
		.Inner
		.Actor
		.try_send(Command::Invalidate { Reply: Invalidate_Tx })
		.expect("enqueue invalidate");

	let Refused = Run_Rx
		.await
		.expect("run reply")
		.expect_err("invalidate must supersede the in-flight run");

	assert_eq!(Refused.Kind, Error_Kind::Invalidated);

	assert!(Refused.Message.contains("superseded"), "{}", Refused.Message);

	assert_eq!(Invalidate_Rx.await.expect("invalidate reply"), 1);

	// Let the already-admitted operation settle; its completion must be
	// rejected as stale instead of being applied to the new generation.
	for _ in 0..2000 {
		if Handle.Snapshot().Counters.Stale >= 1 {
			break;
		}

		tokio::task::yield_now().await;
	}

	let View = Handle.Snapshot();

	assert_eq!(View.Generation, 1);

	assert_eq!(View.Counters.Runs_Submitted, 1);

	assert_eq!(View.Counters.Runs_Invalidated, 1);

	assert_eq!(View.Counters.Stale, 1);

	assert_eq!(View.Counters.Runs_Completed, 0);

	assert!(View.Active.is_none());

	assert!(
		View.Ledger
			.iter()
			.any(|Each| Each.Outcome == Record_Kind::Invalidated)
	);

	assert!(
		View.Ledger.iter().any(|Each| Each.Outcome == Record_Kind::Stale)
	);

	// The new generation admits a fresh run.
	let Report = Handle
		.Run(&Plan_Of(&[(Stage_Kind::Verify, "verify")]))
		.await
		.expect("a fresh run is admitted after invalidation");

	assert_eq!(Report.Generation, 1);

	assert_eq!(Report.Outcome, Run_Outcome::Completed);
}

use tokio::sync::oneshot;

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
