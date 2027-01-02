//! # Build::Coordinator::Test::Check_Mode_Refuses_Writing_Stage_And_Enters_Read_Only_Guard: check mode refuses a writing stage and enters the read-only guard

#[tokio::test]
async fn Fn() {
	let Calls: Arc<Std_Mutex<usize>> = Arc::new(Std_Mutex::new(0));

	let Calls_Runner = Arc::clone(&Calls);

	let Runner: Runner = Arc::new(move |Invocation: &Invocation| {
		*Calls_Runner.lock().unwrap_or_else(|Each| Each.into_inner()) += 1;

		if Invocation.Mode == Run_Mode::Check
			&& !::Facts::Read_Only::Active()
		{
			return Err(String::from(
				"check stage ran without the read-only facts guard",
			));
		}

		Ok(String::from("checked"))
	});

	let Handle = Start(Options::default(), Runner, |_| {});

	let Writing = Plan_Of(&[
		(Stage_Kind::Resolve, "resolve"),
		(Stage_Kind::Build, "build"),
	]);

	let Refused = Handle
		.Run_Checked(&Writing)
		.await
		.expect_err("Check mode must refuse a writing stage");

	assert_eq!(Refused.Kind, Error_Kind::Not_Read_Only);

	assert_eq!(Refused.Stage, Some(Stage_Kind::Build));

	assert_eq!(*Calls.lock().unwrap_or_else(|Each| Each.into_inner()), 0);

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Rejected, 1);

	assert_eq!(View.Counters.Runs_Submitted, 0);

	assert!(View.Last.is_none());

	let Read_Only_Plan = Plan_Of(&[
		(Stage_Kind::Facts, "facts"),
		(Stage_Kind::Verify, "verify"),
	]);

	let Report = Handle
		.Run_Checked(&Read_Only_Plan)
		.await
		.expect("read-only check plan runs");

	assert_eq!(Report.Outcome, Run_Outcome::Completed);

	assert_eq!(*Calls.lock().unwrap_or_else(|Each| Each.into_inner()), 2);

	// The guard is thread-local to the blocking worker; the caller's thread
	// is not left read-only.
	assert!(!::Facts::Read_Only::Active());

	let View = Handle.Snapshot();

	assert_eq!(View.Counters.Runs_Completed, 1);

	assert_eq!(View.Counters.Stages_Completed, 2);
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
