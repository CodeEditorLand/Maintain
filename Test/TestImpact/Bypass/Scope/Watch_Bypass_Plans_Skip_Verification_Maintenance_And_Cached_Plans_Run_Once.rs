//! # Test::TestImpact::Bypass::Scope::Watch_Bypass_Plans_Skip_Verification_Maintenance_And_Cached_Plans_Run_Once: Watch bypass plans skip verification maintenance and cached plans run once.

/// Watch bypass plans skip verification maintenance and cached plans run once.
#[test]
fn Watch_Bypass_Plans_Skip_Verification_Maintenance_And_Cached_Plans_Run_Once()
{
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("watch-bypass");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",
		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,
		"Element/Common/Source/A.ts",
		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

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

	let Shard_Stage = "Maintain.Provenance.Shard";

	let Shard_Namespace = Incremental::Namespace_For_Stage(Shard_Stage);

	let Stale_Shard_Identity = Incremental::Identity_From_Digests(
		&Shard_Namespace,
		Shard_Stage,
		"retired-shard",
		"input",
		"owner",
		"gen",
		"config",
	)
	.expect("stale shard identity");

	assert!(Incremental::Record(
		Root,
		&Stale_Shard_Identity,
		Shard_Stage,
		"retired-shard",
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

	let Repo_Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

	let mut Selected = LibraryMaintain::Build::Watch::Map::Fn(
		&Repo_Root,
		&LibraryMaintain::Build::Watch::Batch::Struct::From_Paths(
			&Repo_Root,
			&[String::from("Element/Maintain/Configuration/Source/Gate.rs")],
		),
	)
	.expect("selected watch plan");

	Selected.Changed =
		vec![String::from("Element/Maintain/Configuration/Source/Registry.rs")];

	assert!(!Selected.Bypasses_Cache());

	let mut Full = Selected.clone();

	Full.Full_Fallback = false;

	Full.Verification.Mode = LibraryMaintain::Validate::Select::Mode::Full;

	assert!(Full.Bypasses_Cache());

	assert_eq!(
		LibraryMaintain::Build::Watch::Invalidate_Plan::Fn(Root, &Full, false),
		0
	);

	assert!(Impact::Cached(Root, &Suite, false));

	assert_eq!(Incremental::Last_Prune(), None);

	assert!(
		LibraryMaintain::Build::Watch::Prune_Plan::Fn(Root, &Full, false).is_none()
	);

	assert_eq!(Incremental::Last_Prune(), None);

	assert_eq!(
		LibraryMaintain::Build::Watch::Invalidate_Plan::Fn(Root, &Selected, true),
		0
	);

	assert!(Impact::Cached(Root, &Suite, false));

	assert!(
		LibraryMaintain::Build::Watch::Prune_Plan::Fn(Root, &Selected, true)
			.is_none()
	);

	assert!(
		LibraryMaintain::Build::Watch::Invalidate_Plan::Fn(Root, &Selected, false)
			>= 1
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	let Pruned =
		LibraryMaintain::Build::Watch::Prune_Plan::Fn(Root, &Selected, false)
			.expect("cached prune report");

	assert_eq!(Pruned.Failed, 0);

	assert!(Pruned.Invalidated >= 1);

	assert!(
		Pruned.Namespaces.iter().any(|Each| Each.Namespace == "maintain-test")
	);

	assert!(Pruned.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-gate"
			&& Each.Namespace != "maintain-typescript-validity"
	}));

	assert!(Pruned.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard" && Each.Pruned >= 1
	}));

	assert!(Pruned.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-validate"
			&& Each.Namespace != "maintain-validate-certificate"
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Name == "retired-shard"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-gate" && Each.Name == "Corrupt_Gate_Slot"
	}));

	assert_eq!(Incremental::Last_Prune().expect("last prune snapshot"), Pruned);

	let Test_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Selected,

		Changed: vec![String::from(
			"Element/Maintain/Configuration/Source/Registry.rs",
		)],

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	{
		let _Deferred =
			LibraryMaintain::Test::Cache::Defer_Maintenance_Scope::Enter();

		assert!(LibraryMaintain::Test::Cache::Maintenance_Deferred());

		let Inside =
			LibraryMaintain::Test::Cache::Maintain(Root, &Test_Plan, false);

		assert_eq!(Inside, Incremental::Prune_Report::default());
	}

	assert!(!LibraryMaintain::Test::Cache::Maintenance_Deferred());

	let Outside =
		LibraryMaintain::Test::Cache::Maintain(Root, &Test_Plan, false);

	assert_eq!(Outside.Failed, 0);

	Incremental::Reset_Prune_State();
}

use std::path::Path;

use LibraryMaintain::{
	Test::Impact::{self, Mode, Plan, Suite},
	Validate::Incremental,
};
use TestSupport::{Environment, Scratch, Serial};

use crate::Support::{
	Temp::Fn as Temp,
	TypeScript_Suite::Fn as TypeScript_Suite,
};
