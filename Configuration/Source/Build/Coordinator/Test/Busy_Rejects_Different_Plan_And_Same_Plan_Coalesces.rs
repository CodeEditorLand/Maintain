//! # Build::Coordinator::Test::Busy_Rejects_Different_Plan_And_Same_Plan_Coalesces: busy rejects a different plan and the same plan coalesces

#[tokio::test]
async fn Fn() {
	let Gate = Gate::New();

	let Held = Arc::clone(&Gate);

	let Calls: Arc<Std_Mutex<usize>> = Arc::new(Std_Mutex::new(0));

	let Calls_Runner = Arc::clone(&Calls);

	let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
		*Calls_Runner.lock().unwrap_or_else(|Each| Each.into_inner()) += 1;

		if Invocation.Stage.Kind == Stage_Kind::Build {
			Held.Wait();
		}

		Ok(String::from("ok"))
	});

	let Handle = Start(Options::default(), Runner, |_| {});

	let Plan = Plan_Of(&[
		(Stage_Kind::Resolve, "resolve"),
		(Stage_Kind::Build, "build"),
	]);

	let Other = Plan_Of(&[(Stage_Kind::Resolve, "resolve")]);

	let First_Handle = Handle.clone();

	let First_Plan = Plan.clone();

	let First =
		tokio::spawn(async move { First_Handle.Run(&First_Plan).await });

	for _ in 0..2000 {
		let Ready = Handle
			.Snapshot()
			.Active
			.as_ref()
			.is_some_and(|Run| Run.Current == Some(1));

		if Ready {
			break;
		}

		tokio::task::yield_now().await;
	}

	let Second_Handle = Handle.clone();

	let Second_Plan = Plan.clone();

	let Second =
		tokio::spawn(async move { Second_Handle.Run(&Second_Plan).await });

	for _ in 0..2000 {
		let Joined = Handle
			.Snapshot()
			.Active
			.as_ref()
			.is_some_and(|Run| Run.Waiters == 2);

		if Joined {
			break;
		}

		tokio::task::yield_now().await;
	}

	assert_eq!(Handle.Snapshot().Active.expect("active run").Waiters, 2);

	let Busy = Handle
		.Run(&Other)
		.await
		.expect_err("a different plan must be refused while busy");

	assert_eq!(Busy.Kind, Error_Kind::Busy);

	assert!(Busy.Message.contains("busy"), "{}", Busy.Message);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Rejected, 1);

	assert_eq!(View.Counters.Coalesced, 1);

	Gate.Release();

	let First_Report = First.await.expect("join").expect("first run");

	let Second_Report = Second.await.expect("join").expect("second run");

	assert_eq!(First_Report, Second_Report);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Runs_Submitted, 1);

	assert_eq!(View.Counters.Runs_Completed, 1);

	assert_eq!(View.Counters.Coalesced, 1);

	assert_eq!(View.Counters.Rejected, 1);

	assert_eq!(View.Counters.Stages_Completed, 2);

	assert_eq!(*Calls.lock().unwrap_or_else(|Each| Each.into_inner()), 2);

	let Next = Handle
		.Run(&Other)
		.await
		.expect("a new plan is admitted after settlement");

	assert_eq!(Next.Outcome, Run_Outcome::Completed);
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
