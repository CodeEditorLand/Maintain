//! # Build::Coordinator::Test::Cancel_Settles_Running_Stage_And_Late_Result_Is_Not_Applied: cancel settles the running stage and a late result is not applied

#[tokio::test]
async fn Fn() {
	let Gate = Gate::New();

	let Held = Arc::clone(&Gate);

	let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
		Held.Wait();

		Ok(format!("finished {}", Invocation.Stage.Name))
	});

	let Handle = Start(Options::default(), Runner, |_| {});

	let Plan = Plan_Of(&[
		(Stage_Kind::Prepare, "prepare"),
		(Stage_Kind::Execute, "execute"),
	]);

	let Waiter_Handle = Handle.clone();

	let Waiter_Plan = Plan.clone();

	let Waiter =
		tokio::spawn(async move { Waiter_Handle.Run(&Waiter_Plan).await });

	let mut Op: Option<RequestKey> = None;

	for _ in 0..2000 {
		let View = Handle.Snapshot();

		if let Some(Active) = View.Active.as_ref() {
			if Active.Stages[0].State == Stage_State::Running {
				Op = Active.Stages[0].Op;

				break;
			}
		}

		tokio::task::yield_now().await;
	}

	let Op = Op.expect("a running stage must expose its operation key");

	assert!(Handle.Cancel(Op).await.expect("cancel reply"));

	Gate.Release();

	let Error = Waiter
		.await
		.expect("join")
		.expect_err("a cancelled run must refuse");

	assert_eq!(Error.Kind, Error_Kind::Cancelled);

	assert_eq!(Error.Stage, Some(Stage_Kind::Prepare));

	assert!(Error.Message.contains("cancelled"), "{}", Error.Message);

	for _ in 0..2000 {
		let View = Handle.Snapshot();

		if View.Counters.Runs_Cancelled == 1 && View.Active.is_none() {
			break;
		}

		tokio::task::yield_now().await;
	}

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Runs_Cancelled, 1);

	assert_eq!(View.Counters.Stages_Cancelled, 1);

	assert_eq!(View.Counters.Stages_Skipped, 1);

	assert_eq!(View.Counters.Stages_Completed, 0);

	assert_eq!(View.Counters.Runs_Completed, 0);

	let Last = View.Last.expect("last run view");

	assert_eq!(Last.Outcome, Run_Outcome::Cancelled);

	assert_eq!(Last.Stages[0].State, Stage_State::Cancelled);

	assert_eq!(Last.Stages[1].State, Stage_State::Skipped);

	// Cancelling a stale key never wins.
	assert!(!Handle.Cancel(Op).await.expect("stale cancel reply"));
}

use ::Reactor::RequestKey;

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
