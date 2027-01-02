//! # Test::TestImpact::Bypass::Scope::Provenance_Prune_Outcomes_Is_NoOp_Under_Bypass_Scope: Provenance prune outcomes is a no-op under bypass scope.

/// Provenance prune outcomes is a no-op under bypass scope.
#[test]
fn Provenance_Prune_Outcomes_Is_NoOp_Under_Bypass_Scope() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("provenance-prune-bypass");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Shard_Stage = "Maintain.Provenance.Shard";

	let Shard_Namespace = Incremental::Namespace_For_Stage(Shard_Stage);

	let Identity = Incremental::Identity_From_Digests(
		&Shard_Namespace,
		Shard_Stage,
		"retired-shard",
		"input",
		"owner",
		"gen",
		"config",
	)
	.expect("shard identity");

	assert!(Incremental::Record(Root, &Identity, Shard_Stage, "retired-shard"));

	let Throwaway_Identity = Incremental::Identity_From_Digests(
		&Shard_Namespace,
		Shard_Stage,
		"throwaway-shard",
		"input",
		"owner",
		"gen",
		"config",
	)
	.expect("throwaway shard identity");

	assert!(Incremental::Record(
		Root,
		&Throwaway_Identity,
		Shard_Stage,
		"throwaway-shard",
	));

	assert!(Incremental::Invalidate(Root, Shard_Stage, "throwaway-shard") >= 1);

	assert!(Incremental::Last_Invalidated() >= 1);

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

	let Seeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Seeded);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		LibraryMaintain::Provenance::Run::Prune_Outcomes(Root);
	}

	assert!(Incremental::Last_Prune().is_none());

	assert!(Incremental::Last_Invalidated() >= 1);

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		1
	);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Name == "retired-shard"
	}));

	LibraryMaintain::Provenance::Run::Prune_Outcomes(Root);

	let Pruned = Incremental::Last_Prune().expect("provenance prune snapshot");

	assert!(Pruned.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard" && Each.Pruned >= 1
	}));

	assert!(Pruned.Invalidated >= 1);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		2
	);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-provenance-shard"
			&& Each.Name == "retired-shard"
	}));

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
