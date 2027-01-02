//! # Test::TestImpact::Prune::Maintenance::Prune_Maintenance_Except_Retires_Regenerate_Shard_Scenario_And_Certificate_Rows: Prune maintenance except retires regenerate, shard, scenario and certificate rows.

/// Prune maintenance except retires regenerate, shard, scenario and certificate rows.
#[test]
fn Prune_Maintenance_Except_Retires_Regenerate_Shard_Scenario_And_Certificate_Rows()
 {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("maintenance-all-predicates");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let Active_Regenerate = LibraryMaintain::Build::Pipeline::Stage::All()[0]
		.Checkpoint_Key()
		.to_string();

	assert!(Record("Maintain.Regenerate", &Active_Regenerate));

	assert!(Record("Maintain.Regenerate", "retired-stage-key"));

	let Active_Shard = LibraryMaintain::Provenance::Shard::Active_Names()
		.into_iter()
		.next()
		.expect("active shard name");

	assert!(Record("Maintain.Provenance.Shard", &Active_Shard));

	assert!(Record("Maintain.Provenance.Shard", "retired-shard"));

	let Active_Certificates =
		LibraryMaintain::Validate::Certificate::Active_Paths();

	if let Some(Active_Certificate) = Active_Certificates.first() {
		assert!(Record("Maintain.Validate.Certificate", Active_Certificate));
	}

	assert!(Record("Maintain.Validate.Certificate", "retired-certificate"));

	assert!(Record("Maintain.Test", "scenario:retired-manifest-id"));

	assert!(Record("Maintain.Test", "scenario:runner-selftest"));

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

	assert!(Record("Maintain.Validate", "Validator_A"));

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

	let Report = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
		Root,
		Incremental::Generic_Prune_Excluded_Namespaces,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-regenerate"
			&& Each.Pruned >= 1
			&& Each.Kept >= 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Pruned >= 1
			&& Each.Kept >= 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Pruned >= 1 && Each.Kept >= 2
	}));

	assert!(Report.Namespaces.iter().all(|Each| {
		!Incremental::Generic_Prune_Excluded_Namespaces
			.contains(&Each.Namespace.as_str())
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-regenerate"
			&& Each.Name == "retired-stage-key"
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Name == "retired-shard"
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:retired-manifest-id"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:runner-selftest"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-regenerate"
			&& Each.Name == Active_Regenerate
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Name == Active_Shard
	}));

	assert!(Impact::Cached(Root, &Suite, false));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-gate" && Each.Name == "Corrupt_Gate_Slot"
	}));

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		1
	);

	assert_eq!(Incremental::Last_Prune().expect("last prune snapshot"), Report);

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
