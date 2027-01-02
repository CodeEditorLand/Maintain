//! # Test::VerifyCacheGc::Gate::Gate_Prune_Owned_Targets_Gate_Namespaces_And_Maintenance_Except_Excludes_Them: gate prune-owned targets gate namespaces and maintenance except excludes them.

/// Gate prune-owned targets gate namespaces and maintenance except excludes them.
#[test]
fn Gate_Prune_Owned_Targets_Gate_Namespaces_And_Maintenance_Except_Excludes_Them()
 {
	let _Serial = Serial::Fn();

	let Temp = Temp("gate-owned");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	assert!(Pass(Root, Incremental::Stage_Gate, "ProfileMatrixCheck", "gen-catalogue"));

	assert!(Pass(
		Root,
		Incremental::Stage_Gate,
		"ProfileMatrixCheck/outcome",
		"gen-catalogue-file"
	));

	assert!(Pass(Root, Incremental::Stage_Gate, "RetiredGate", "gen-retired"));

	assert!(Pass(
		Root,
		"TypeScriptValidity",
		"Element/Common/Source/A.ts",
		"gen-ts"
	));

	assert!(Pass(
		Root,
		"Maintain.Test",
		"scenario:retired-scenario",
		"gen-retired-scenario"
	));

	assert!(Pass(
		Root,
		"Maintain.Validate.Certificate",
		"Removed/Certificate.json",
		"gen-removed-cert"
	));

	let Shard_Names = LibraryMaintain::Validate::Shard::Names();

	let Active_Shard = Shard_Names[0].clone();

	assert!(Pass(
		Root,
		"Maintain.Provenance.Shard",
		&Active_Shard,
		"gen-shard-active"
	));

	assert!(Pass(
		Root,
		"Maintain.Provenance.Shard",
		"Retired",
		"gen-shard-retired"
	));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Gate_Corrupt = Hosted::Cache::Key::Key::Of(
		"maintain-gate",
		"Corrupt_Gate",
		"producer",
		"source",
	)
	.expect("gate corrupt key");

	assert!(
		Manager
			.Write(&Gate_Corrupt, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Test_Corrupt = Hosted::Cache::Key::Key::Of(
		"maintain-test",
		"Corrupt_Test",
		"producer",
		"source",
	)
	.expect("test corrupt key");

	assert!(
		Manager
			.Write(&Test_Corrupt, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	let Excluded = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
		Root,
		Incremental::Gate_Owned_Namespaces,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Excluded.Failed, 0);

	assert!(Excluded.Namespaces.iter().all(|Each| {
		!Incremental::Gate_Owned_Namespaces.contains(&Each.Namespace.as_str())
	}));

	assert!(
		Names(Root, "maintain-gate").iter().any(|Each| Each == "RetiredGate")
	);

	assert!(
		Names(Root, "maintain-gate").iter().any(|Each| Each == "Corrupt_Gate")
	);

	assert!(
		Names(Root, "maintain-typescript-validity")
			.iter()
			.any(|Each| Each == "Element/Common/Source/A.ts")
	);

	let Test_Names = Names(Root, "maintain-test");

	assert!(!Test_Names.iter().any(|Each| Each == "scenario:retired-scenario"));

	assert!(!Test_Names.iter().any(|Each| Each == "Corrupt_Test"));

	assert!(
		!Names(Root, "maintain-validate-certificate")
			.iter()
			.any(|Each| Each == "Removed/Certificate.json")
	);

	assert!(
		Names(Root, "maintain-provenance-shard")
			.iter()
			.any(|Each| Each == &Active_Shard)
	);

	assert!(
		!Names(Root, "maintain-provenance-shard")
			.iter()
			.any(|Each| Each == "Retired")
	);

	Incremental::Reset_Prune_State();

	LibraryMaintain::Gate::Incremental::Prune_Owned(std::path::Path::new(""));

	assert!(Incremental::Last_Prune().is_none());

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		LibraryMaintain::Gate::Incremental::Prune_Owned(Root);
	}

	assert!(Incremental::Last_Prune().is_none());

	assert!(
		Names(Root, "maintain-gate").iter().any(|Each| Each == "RetiredGate")
	);

	Hosted::Stage::Reset();

	Incremental::Reset_Prune_State();

	LibraryMaintain::Gate::Incremental::Prune_Owned(Root);

	let Gate_Names = Names(Root, "maintain-gate");

	assert!(Gate_Names.iter().any(|Each| Each == "ProfileMatrixCheck"));

	assert!(Gate_Names.iter().any(|Each| Each == "ProfileMatrixCheck/outcome"));

	assert!(!Gate_Names.iter().any(|Each| Each == "RetiredGate"));

	assert!(!Gate_Names.iter().any(|Each| Each == "Corrupt_Gate"));

	assert!(
		Names(Root, "maintain-typescript-validity")
			.iter()
			.any(|Each| Each == "Element/Common/Source/A.ts")
	);

	let Last = Incremental::Last_Prune().expect("gate prune snapshot");

	assert!(Last.Pruned >= 1);

	assert!(Last.Corrupt >= 1);

	assert!(Last.Namespaces.iter().all(|Each| {
		Incremental::Gate_Owned_Namespaces.contains(&Each.Namespace.as_str())
	}));

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		1
	);
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Names::Fn as Names;
use crate::Support::Pass::Fn as Pass;
use crate::Support::Temp::Fn as Temp;