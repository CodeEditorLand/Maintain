//! # Build::Coordinator::Test::Stage_Failure_Stops_Later_Stages_And_Preserves_Message: stage failure stops later stages and preserves the message

#[tokio::test]
async fn Fn() {
	let Calls: Arc<Std_Mutex<Vec<String>>> =
		Arc::new(Std_Mutex::new(Vec::new()));

	let Calls_Runner = Arc::clone(&Calls);

	let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
		Calls_Runner
			.lock()
			.unwrap_or_else(|Each| Each.into_inner())
			.push(Invocation.Stage.Name.clone());

		match Invocation.Stage.Kind {
			Stage_Kind::Derive => Err(String::from("derive exploded")),

			_ => Ok(String::from("ok")),
		}
	});

	let Handle = Start(Options::default(), Runner, |_| {});

	let Plan = Plan_Of(&[
		(Stage_Kind::Resolve, "resolve"),
		(Stage_Kind::Derive, "derive"),
		(Stage_Kind::Build, "build"),
	]);

	let Error = Handle
		.Run(&Plan)
		.await
		.expect_err("a derive failure must fail the run");

	assert_eq!(Error.Kind, Error_Kind::Failed);

	assert_eq!(Error.Stage, Some(Stage_Kind::Derive));

	assert_eq!(Error.Message, "derive exploded");

	assert_eq!(
		*Calls.lock().unwrap_or_else(|Each| Each.into_inner()),
		vec![String::from("resolve"), String::from("derive")]
	);

	let View = Handle.Snapshot();

	let Last = View.Last.expect("last run view");

	assert_eq!(Last.Outcome, Run_Outcome::Failed);

	assert_eq!(
		Last.Stages
			.iter()
			.map(|Each| Each.State)
			.collect::<Vec<Stage_State>>(),
		vec![
			Stage_State::Completed,
			Stage_State::Failed,
			Stage_State::Skipped,
		]
	);

	assert_eq!(Last.Stages[1].Detail.as_deref(), Some("derive exploded"));

	assert_eq!(View.Counters.Runs_Failed, 1);

	assert_eq!(View.Counters.Runs_Completed, 0);

	assert_eq!(View.Counters.Stages_Completed, 1);

	assert_eq!(View.Counters.Stages_Failed, 1);

	assert_eq!(View.Counters.Stages_Skipped, 1);

	assert!(View.Ledger.iter().any(|Each| {
		Each.Scope == Record_Scope::Stage
			&& Each.Outcome == Record_Kind::Failed
			&& Each.Detail.as_deref() == Some("derive exploded")
	}));

	assert!(View.Ledger.iter().any(|Each| {
		Each.Scope == Record_Scope::Run
			&& Each.Outcome == Record_Kind::Failed
			&& Each.Stage == Some(Stage_Kind::Derive)
	}));

	// A failed run releases the session for the next plan.
	let Next = Handle
		.Run(&Plan_Of(&[(Stage_Kind::Resolve, "resolve")]))
		.await
		.expect("a new run is admitted after settlement");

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
