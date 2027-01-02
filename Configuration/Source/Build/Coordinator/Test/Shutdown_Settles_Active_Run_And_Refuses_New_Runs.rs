//! # Build::Coordinator::Test::Shutdown_Settles_Active_Run_And_Refuses_New_Runs: shutdown settles the active run and refuses new runs

#[tokio::test]
async fn Fn() {
	let Gate = Gate::New();

	let Held = Arc::clone(&Gate);

	let Runner: Runner = Arc::new(move |_: &Invocation| {
		Held.Wait();

		Ok(String::from("late"))
	});

	let Handle = Start(Options::default(), Runner, |_| {});

	let Plan = Plan_Of(&[(Stage_Kind::Prepare, "prepare")]);

	let Waiter_Handle = Handle.clone();

	let Waiter_Plan = Plan.clone();

	let Waiter =
		tokio::spawn(async move { Waiter_Handle.Run(&Waiter_Plan).await });

	for _ in 0..2000 {
		let Running =
			Handle.Snapshot().Active.as_ref().is_some_and(|Run| {
				Run.Stages[0].State == Stage_State::Running
			});

		if Running {
			break;
		}

		tokio::task::yield_now().await;
	}

	Handle
		.Inner
		.Actor
		.try_send(Command::Shutdown)
		.expect("enqueue shutdown");

	Gate.Release();

	let Error = Waiter
		.await
		.expect("join")
		.expect_err("shutdown must settle the active run");

	assert_eq!(Error.Kind, Error_Kind::Invalidated);

	assert!(Error.Message.contains("shutting down"), "{}", Error.Message);

	for _ in 0..2000 {
		if Handle.Snapshot().Closed {
			break;
		}

		tokio::task::yield_now().await;
	}

	let View = Handle.Snapshot();

	assert!(View.Closed);

	assert!(View.Active.is_none());

	assert_eq!(View.Counters.Runs_Invalidated, 1);

	assert!(View.Ledger.iter().any(|Each| {
		Each.Outcome == Record_Kind::Invalidated
			&& Each.Detail.as_deref()
				== Some("build coordinator is shutting down")
	}));

	let Refused = Handle
		.Run(&Plan)
		.await
		.expect_err("a closed coordinator refuses new runs");

	assert_eq!(Refused.Kind, Error_Kind::Closed);

	assert!(Refused.Message.contains("shut down"), "{}", Refused.Message);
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
