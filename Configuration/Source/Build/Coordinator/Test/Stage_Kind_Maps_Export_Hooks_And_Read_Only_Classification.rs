//! # Build::Coordinator::Test::Stage_Kind_Maps_Export_Hooks_And_Read_Only_Classification: stage kind maps export hooks and read-only classification

#[test]
fn Fn() {
	for (Hook, Kind) in [
		("resolve", Stage_Kind::Resolve),
		("derive", Stage_Kind::Derive),
		("compile", Stage_Kind::Compile),
		("stage", Stage_Kind::Stage),
		("build", Stage_Kind::Build),
		("package", Stage_Kind::Package),
		("verify", Stage_Kind::Verify),
		("settle", Stage_Kind::Settle),
	] {
		assert_eq!(Stage_Kind::From_Hook(Hook), Some(Kind));
	}

	assert_eq!(Stage_Kind::From_Hook("retire"), None);

	assert_eq!(Stage_Kind::From_Hook("facts"), None);

	assert_eq!(Stage_Kind::From_Hook("extract-facts"), None);

	for (ID, Kind) in [
		("prepare", Stage_Kind::Prepare),
		("execute", Stage_Kind::Execute),
		("size", Stage_Kind::Size),
		("package", Stage_Kind::Package),
	] {
		assert_eq!(Stage_Kind::From_Legacy_Stage(ID), Some(Kind.clone()));

		assert_eq!(Kind.As_Str(), ID);
	}

	assert_eq!(Stage_Kind::From_Legacy_Stage("resolve"), None);

	assert_eq!(Stage_Kind::From_Legacy_Stage("facts"), None);

	assert_eq!(Stage_Kind::From_Legacy_Stage("extract-facts"), None);

	assert!(Stage_Kind::Resolve.Is_Read_Only());

	assert!(Stage_Kind::Facts.Is_Read_Only());

	assert!(Stage_Kind::Derive.Is_Read_Only());

	assert!(Stage_Kind::Verify.Is_Read_Only());

	assert!(Stage_Kind::Size.Is_Read_Only());

	assert!(!Stage_Kind::Prepare.Is_Read_Only());

	assert!(!Stage_Kind::Execute.Is_Read_Only());

	assert!(!Stage_Kind::Build.Is_Read_Only());

	assert!(!Stage_Kind::Package.Is_Read_Only());

	assert!(!Stage_Kind::Settle.Is_Read_Only());

	assert!(!Stage_Kind::Named(String::from("custom")).Is_Read_Only());

	let Plan = Plan_Of(&[
		(Stage_Kind::Resolve, "resolve"),
		(Stage_Kind::Build, "build"),
	]);

	assert_eq!(
		Plan.First_Writing_Stage().map(|Each| &Each.Kind),
		Some(&Stage_Kind::Build)
	);

	assert_ne!(
		Plan.Key(),
		Plan_Of(&[(Stage_Kind::Resolve, "resolve")]).Key()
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
