//! # Build::Coordinator::Test::Zero_Timeout_Settles_TimedOut: zero timeout settles the run timed out

#[tokio::test]
async fn Fn() {
	let Runner: Runner =
		Arc::new(|_: &Invocation| Ok(String::from("too late")));

	let Handle = Start(
		Options { Timeout: Duration::ZERO, ..Options::default() },
		Runner,
		|_| {},
	);

	let Plan = Plan_Of(&[
		(Stage_Kind::Verify, "verify"),
		(Stage_Kind::Settle, "settle"),
	]);

	let Error = Handle
		.Run(&Plan)
		.await
		.expect_err("zero timeout must settle TimedOut");

	assert_eq!(Error.Kind, Error_Kind::Timed_Out);

	assert_eq!(Error.Stage, Some(Stage_Kind::Verify));

	assert!(Error.Message.contains("deadline"), "{}", Error.Message);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Runs_Timed_Out, 1);

	assert_eq!(View.Counters.Stages_Timed_Out, 1);

	assert_eq!(View.Counters.Stages_Skipped, 1);

	assert_eq!(View.Counters.Runs_Completed, 0);

	let Last = View.Last.expect("last run view");

	assert_eq!(Last.Stages[0].State, Stage_State::Timed_Out);

	assert_eq!(Last.Stages[1].State, Stage_State::Skipped);

	assert!(View.Ledger.iter().any(|Each| {
		Each.Scope == Record_Scope::Stage
			&& Each.Outcome == Record_Kind::Timed_Out
	}));
}

use std::time::Duration;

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
