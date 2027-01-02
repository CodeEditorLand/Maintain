//! # Build::Coordinator::Test::Empty_Plan_Completes_Without_A_Stage: an empty plan completes without a stage

#[tokio::test]
async fn Fn() {
	let Calls: Arc<Std_Mutex<usize>> = Arc::new(Std_Mutex::new(0));

	let Calls_Runner = Arc::clone(&Calls);

	let Runner: Runner = Arc::new(move |_: &Invocation| {
		*Calls_Runner.lock().unwrap_or_else(|Each| Each.into_inner()) += 1;

		Ok(String::new())
	});

	let Handle = Start(Options::default(), Runner, |_| {});

	let Report = Handle
		.Run(&Plan::New(Vec::new()))
		.await
		.expect("an empty plan completes");

	assert_eq!(Report.Outcome, Run_Outcome::Completed);

	assert!(Report.Stages.is_empty());

	assert_eq!(*Calls.lock().unwrap_or_else(|Each| Each.into_inner()), 0);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Runs_Submitted, 1);

	assert_eq!(View.Counters.Runs_Completed, 1);

	assert_eq!(View.Counters.Stages_Started, 0);

	assert!(View.Active.is_none());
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
