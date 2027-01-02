//! # Build::Coordinator::Test::Stage_Timeout_Override_Beats_Session_Timeout: stage timeout override beats the session timeout

#[tokio::test]
async fn Fn() {
	let Runner: Runner =
		Arc::new(|_: &Invocation| Ok(String::from("too late")));

	let Handle = Start(Options::default(), Runner, |_| {});

	let Plan = Plan::New(vec![
		Stage_Spec::New(Stage_Kind::Verify, "verify")
			.With_Timeout(Duration::ZERO),
	]);

	let Error = Handle
		.Run(&Plan)
		.await
		.expect_err("stage timeout override must apply");

	assert_eq!(Error.Kind, Error_Kind::Timed_Out);

	assert_eq!(Error.Stage, Some(Stage_Kind::Verify));

	assert!(Error.Message.contains("deadline"), "{}", Error.Message);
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
