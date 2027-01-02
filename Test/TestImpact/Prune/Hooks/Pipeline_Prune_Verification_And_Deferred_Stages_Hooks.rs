//! # Test::TestImpact::Prune::Hooks::Pipeline_Prune_Verification_And_Deferred_Stages_Hooks: Pipeline prune verification and deferred stages hooks.

/// Pipeline prune verification and deferred stages hooks.
#[test]
fn Pipeline_Prune_Verification_And_Deferred_Stages_Hooks() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("pipeline-cache");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let A = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",
		"Element/Common/Source/A.ts",
	);

	let C = TypeScript_Suite(
		"ts:Element/Common/Source/C.ts",
		"Element/Common/Source/C.ts",
	);

	Scratch::Write::Fn(
		Root,
		"Element/Common/Source/A.ts",
		"export const a = 1;\n",
	);

	Scratch::Write::Fn(
		Root,
		"Element/Common/Source/C.ts",
		"export const c = 1;\n",
	);

	assert!(Impact::Record(Root, &A, false));

	assert!(Impact::Record(Root, &C, false));

	let Regenerate_Namespace =
		Incremental::Namespace_For_Stage("Maintain.Regenerate");

	let Stale_Regenerate = "retired-stage-key";

	let Stale_Identity = Incremental::Identity_From_Digests(
		&Regenerate_Namespace,
		"Maintain.Regenerate",
		Stale_Regenerate,
		"input",
		"owner",
		"gen",
		"config",
	)
	.expect("stale regenerate identity");

	assert!(Incremental::Record(
		Root,
		&Stale_Identity,
		"Maintain.Regenerate",
		Stale_Regenerate,
	));

	let Active_Key = LibraryMaintain::Build::Pipeline::Stage::Enum::All()[0]
		.Checkpoint_Key()
		.to_string();

	let Active_Identity = Incremental::Identity_From_Digests(
		&Regenerate_Namespace,
		"Maintain.Regenerate",
		&Active_Key,
		"input",
		"owner",
		"gen",
		"config",
	)
	.expect("active regenerate identity");

	assert!(Incremental::Record(
		Root,
		&Active_Identity,
		"Maintain.Regenerate",
		&Active_Key,
	));

	let Validate_Stage = "Maintain.Validate";

	let Validate_Namespace = Incremental::Namespace_For_Stage(Validate_Stage);

	let Validate_Identity = Incremental::Identity_From_Digests(
		&Validate_Namespace,
		Validate_Stage,
		"Validator_A",
		"input",
		"owner",
		"gen",
		"config",
	)
	.expect("validate identity");

	assert!(Incremental::Record(
		Root,
		&Validate_Identity,
		Validate_Stage,
		"Validator_A",
	));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-test",
		"Corrupt_Slot",
		"producer-corrupt",
		"source-corrupt",
	)
	.expect("corrupt key");

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Gate_Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-gate",
		"Corrupt_Gate_Slot",
		"producer-corrupt",
		"source-corrupt",
	)
	.expect("gate corrupt key");

	assert!(
		Manager
			.Write(&Gate_Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	std::fs::remove_file(Root.join("Element/Common/Source/C.ts"))
		.expect("remove suite C file");

	let Report = LibraryMaintain::Build::Pipeline::Maintenance::Prune_Verification::Fn(Root);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Corrupt, 1);

	assert!(Report.Pruned >= 1);

	assert!(Report.Kept >= 1);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Stage == "Maintain.Test"
	}));

	assert!(Report.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-gate"
			&& Each.Namespace != "maintain-typescript-validity"
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-regenerate"
			&& Each.Pruned >= 1
			&& Each.Kept >= 1
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-gate" && Each.Name == "Corrupt_Gate_Slot"
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-regenerate" && Each.Name == Stale_Regenerate
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-regenerate" && Each.Name == Active_Key
	}));

	assert!(Report.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-validate"
			&& Each.Namespace != "maintain-validate-certificate"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert_eq!(Incremental::Last_Prune().expect("last prune snapshot"), Report);

	assert!(
		Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);

	let Again = LibraryMaintain::Build::Pipeline::Maintenance::Prune_Verification::Fn(Root);

	assert_eq!(Again.Corrupt, 0);

	assert_eq!(Again.Pruned, 0);

	assert!(Again.Kept >= 1);

	assert_eq!(
		LibraryMaintain::Build::Pipeline::Maintenance::Invalidate_Verification::Fn(
			Root,
			&[String::from("Element/Common/Source/Other.ts")],
		),
		0
	);

	assert!(Impact::Cached(Root, &A, false));

	Incremental::Reset_Prune_State();

	LibraryMaintain::Build::Pipeline::Execution::Run_Stages_Deferred::Fn(Root, &[])
		.expect("deferred stages");

	assert!(Incremental::Last_Prune().is_none());

	assert!(
		!Hosted::Stage::Read()
			.iter()
			.any(|Each| Each.Stage == "Maintain.Verify.CachePrune")
	);

	assert!(
		LibraryMaintain::Build::Pipeline::Maintenance::Invalidate_Verification::Fn(
			Root,
			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs"
			)],
		) >= 1
	);

	assert!(!Impact::Cached(Root, &A, false));

	assert!(Impact::Record(Root, &A, false));

	LibraryMaintain::Build::Pipeline::Execution::Run_Stages::Fn(Root, &[])
		.expect("direct stages");

	let Pruned = Incremental::Last_Prune().expect("direct prune snapshot");

	assert!(Pruned.Invalidated >= 1);

	assert!(Pruned.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Stage == "Maintain.Test"
	}));

	LibraryMaintain::Build::Pipeline::Execution::Run_Stages_Full::Fn(Root, &[])
		.expect("full stages");

	assert_eq!(
		Incremental::Last_Prune().expect("full run keeps snapshot"),
		Pruned
	);

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::{Test::Impact, Validate::Incremental};
use TestSupport::{Environment, Scratch, Serial};

use crate::Support::{
	Temp::Fn as Temp,
	TypeScript_Suite::Fn as TypeScript_Suite,
};
