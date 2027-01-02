//! # Test::TestImpact::Cache::Shared_Outcome_Cache_Ledger_Spans_Validate_Gate_Test_And_Invalidates: The shared outcome cache ledger spans Validate, Gate and Test and invalidates.

/// The shared outcome cache ledger spans Validate, Gate and Test and invalidates.
#[test]
fn Shared_Outcome_Cache_Ledger_Spans_Validate_Gate_Test_And_Invalidates() {
	let _Serial = Serial::Fn();

	let Temp = Temp("shared-ledger");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Clock.ts",
		"export const clock = 1;\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Other.ts",
		"export const other = 1;\n",
	);

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Input_Path = "Element/Common/Source/Clock.ts";

	let Build_Identity = |Stage: &str,

	                      Name: &str|
	 -> Hosted::Stage::Cache::Identity {
		let Row = Incremental::Content_Digest(Root, "shared input", Input_Path)
			.expect("input row");

		let Owner_Row =
			Incremental::Content_Digest(Root, "shared owner", "Element/Common")
				.expect("owner row");

		let Input = Hosted::Stage::Digest_Parts(&[
			Stage,
			Name,
			Row.Kind.as_str(),
			Row.SHA256.as_str(),
		]);

		let Owner = Hosted::Stage::Digest_Parts(&[
			Owner_Row.Kind.as_str(),
			Owner_Row.SHA256.as_str(),
		]);

		let Generator =
			Hosted::Stage::Digest_Parts(&["shared-test", Stage, Name]);

		let Configuration = Incremental::Configuration_Digest(
			Stage,
			Name,
			&[("mode", "shared")],
		);

		Incremental::Identity_From_Digests(
			&Incremental::Namespace_Of(Stage),
			Stage,
			Name,
			&Input,
			&Owner,
			&Generator,
			&Configuration,
		)
		.expect("shared identity")
	};

	let Gate = Build_Identity(Incremental::Stage_Gate, "SharedGateCheck");

	let Validate =
		Build_Identity(Incremental::Stage_Validate, "shared-validator");

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",
		"Element/Common/Source/Clock.ts",
	);

	let Test = Impact::Identity(Root, &Suite, false).expect("test identity");

	let Calls = std::cell::Cell::new(0usize);

	let Gate_First = Incremental::Run_Outcome(
		Root,
		Incremental::Stage_Gate,
		"SharedGateCheck",
		Some(&Gate),
		true,
		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(Gate_First.Recorded);

	assert!(matches!(Gate_First.Cache, Hosted::Stage::Cache_Status::Miss));

	assert_eq!(Calls.get(), 1);

	let Gate_Second = Incremental::Run_Outcome(
		Root,
		Incremental::Stage_Gate,
		"SharedGateCheck",
		Some(&Gate),
		true,
		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(matches!(Gate_Second.Cache, Hosted::Stage::Cache_Status::Hit));

	assert!(!Gate_Second.Recorded);

	assert_eq!(Calls.get(), 1);

	let Validate_First = Incremental::Run_Outcome(
		Root,
		Incremental::Stage_Validate,
		"shared-validator",
		Some(&Validate),
		true,
		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(Validate_First.Recorded);

	assert_eq!(Calls.get(), 2);

	let Test_First = Incremental::Run_Outcome(
		Root,
		Impact::Stage,
		&Suite.Name,
		Some(&Test),
		true,
		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(Test_First.Recorded);

	assert_eq!(Calls.get(), 3);

	let Test_Second = Incremental::Run_Outcome(
		Root,
		Impact::Stage,
		&Suite.Name,
		Some(&Test),
		true,
		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(matches!(Test_Second.Cache, Hosted::Stage::Cache_Status::Hit));

	assert_eq!(Calls.get(), 3);

	let Rows = Incremental::Outcomes(Root);

	assert!(Rows.iter().any(|Each| {
		Each.Stage == Incremental::Stage_Gate
			&& Each.Name == "SharedGateCheck"
			&& Each.Namespace == Incremental::Namespace_Gate
			&& Each.Passed
	}));

	assert!(Rows.iter().any(|Each| {
		Each.Stage == Incremental::Stage_Validate
			&& Each.Name == "shared-validator"
			&& Each.Namespace == Incremental::Namespace_Validate
			&& Each.Passed
	}));

	assert!(Rows.iter().any(|Each| {
		Each.Stage == Impact::Stage
			&& Each.Name == Suite.Name
			&& Each.Namespace == "maintain-test"
			&& Each.Passed
	}));

	assert!(Rows.windows(2).all(|Pair| {
		(Pair[0].Stage.as_str(), Pair[0].Name.as_str())
			<= (Pair[1].Stage.as_str(), Pair[1].Name.as_str())
	}));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Foreign = Hosted::Stage::Cache::Identity::New(
		"maintain-test",
		"foreign",
		"foreign-generator",
	)
	.With_Input("foreign-input")
	.With_Configuration("foreign-config");

	let Foreign_Outputs = vec![Hosted::Stage::Cache::Output {
		At: String::from("derivation:Other#Output"),

		Digest: Hosted::Stage::Digest_Parts(&["other"]),
	}];

	let Foreign_Digest = Hosted::Stage::Cache::Digest_Outputs(&Foreign_Outputs);

	let Foreign_Marker = Hosted::Stage::Cache::Marker::New(
		"Other.Stage",
		&Foreign,
		&Foreign_Digest,
		Foreign_Outputs,
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		Root,
		&Foreign,
		&Foreign_Marker,
	));

	assert!(
		!Incremental::Outcomes(Root).iter().any(|Each| Each.Name == "foreign")
	);

	Scratch::Write::Fn(&Temp.Root, Input_Path, "export const clock = 2;\n");

	let Gate_Changed =
		Build_Identity(Incremental::Stage_Gate, "SharedGateCheck");

	let Gate_Invalidated = Incremental::Run_Outcome(
		Root,
		Incremental::Stage_Gate,
		"SharedGateCheck",
		Some(&Gate_Changed),
		true,
		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(matches!(
		Gate_Invalidated.Cache,
		Hosted::Stage::Cache_Status::Miss
	));

	assert!(Gate_Invalidated.Recorded);

	assert_eq!(Calls.get(), 4);

	let Gate_Hit = Incremental::Run_Outcome(
		Root,
		Incremental::Stage_Gate,
		"SharedGateCheck",
		Some(&Gate_Changed),
		true,
		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(matches!(Gate_Hit.Cache, Hosted::Stage::Cache_Status::Hit));

	assert_eq!(Calls.get(), 4);

	let Failing = Build_Identity("Maintain.Test", "shared-failing");

	let Failed = Incremental::Run_Outcome(
		Root,
		"Maintain.Test",
		"shared-failing",
		Some(&Failing),
		true,
		|| Err(String::from("boom")),
	);

	assert!(Failed.Result.is_err());

	assert!(!Failed.Recorded);

	assert!(Failed.Output_Digest.is_none());

	assert!(
		!Incremental::Outcomes(Root)
			.iter()
			.any(|Each| Each.Name == "shared-failing")
	);

	let Passed = Incremental::Run_Outcome(
		Root,
		"Maintain.Test",
		"shared-failing",
		Some(&Failing),
		true,
		|| {
			Calls.set(Calls.get() + 1);

			Ok(())
		},
	);

	assert!(Passed.Result.is_ok());

	assert!(Passed.Recorded);

	assert_eq!(Calls.get(), 5);

	let Rerun = Incremental::Run_Outcome(
		Root,
		"Maintain.Test",
		"shared-failing",
		Some(&Failing),
		true,
		|| Err(String::from("must-not-run")),
	);

	assert!(Rerun.Result.is_ok());

	assert!(matches!(Rerun.Cache, Hosted::Stage::Cache_Status::Hit));

	assert!(
		Incremental::Content_Digest(
			Root,
			"missing",
			"Element/Common/Source/Missing.ts"
		)
		.is_err()
	);
}

use LibraryMaintain::Test::Impact::{self, Kind, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
