//! # Test::TestImpact::Prune::Hooks::Gate_Cached_Selected_Names_Clears_Stale_Last_Prune_When_Prune_Owned_Skips: Gate cached selected names clear stale last prune when prune owned skips.

/// Gate cached selected names clear stale last prune when prune owned skips.
#[test]
fn Gate_Cached_Selected_Names_Clears_Stale_Last_Prune_When_Prune_Owned_Skips() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("gate-clear-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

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

		let Outcomes = LibraryMaintain::Gate::Incremental::Run_Selected_Names(
			Root,
			&[],
			&[],
			true,
		);

		assert!(Outcomes.is_empty());
	}

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		1
	);

	let Reseeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("reseeded prune"), Reseeded);

	let Uncached = LibraryMaintain::Gate::Incremental::Run_Selected_Names(
		Root,
		&[],
		&[],
		false,
	);

	assert!(Uncached.is_empty());

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		2
	);

	let Reseeded_Again = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(
		Incremental::Last_Prune()
			.expect("reseeded prune before direct owned prune"),
		Reseeded_Again
	);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		LibraryMaintain::Gate::Incremental::Prune_Owned(Root);
	}

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		3
	);

	let Reseeded_Empty = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(
		Incremental::Last_Prune()
			.expect("reseeded prune before empty-root owned prune"),
		Reseeded_Empty
	);

	LibraryMaintain::Gate::Incremental::Prune_Owned(std::path::Path::new(""));

	assert!(Incremental::Last_Prune().is_none());

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		4
	);

	let Throwaway = Incremental::Identity_From_Digests(
		&Incremental::Namespace_For_Stage("Maintain.Gate"),
		"Maintain.Gate",
		"Throwaway_Gate",
		"input",
		"owner",
		"gen",
		"config",
	)
	.expect("gate identity");

	assert!(Incremental::Record(
		Root,
		&Throwaway,
		"Maintain.Gate",
		"Throwaway_Gate",
	));

	let Keep_Gate = Incremental::Identity_From_Digests(
		&Incremental::Namespace_For_Stage("Maintain.Gate"),
		"Maintain.Gate",
		"Keep_Gate",
		"input",
		"owner",
		"gen",
		"config",
	)
	.expect("keep gate identity");

	assert!(Incremental::Record(
		Root,
		&Keep_Gate,
		"Maintain.Gate",
		"Keep_Gate",
	));

	assert!(
		Incremental::Invalidate(Root, "Maintain.Gate", "Throwaway_Gate") >= 1
	);

	assert!(Incremental::Last_Invalidated() >= 1);

	let Cached_Empty = LibraryMaintain::Gate::Incremental::Run_Selected_Names(
		Root,
		&[],
		&[],
		true,
	);

	assert!(Cached_Empty.is_empty());

	let Repopulated =
		Incremental::Last_Prune().expect("cached gate prune snapshot");

	assert!(Repopulated.Namespaces.iter().all(|Each| {
		Incremental::Gate_Owned_Namespaces.contains(&Each.Namespace.as_str())
	}));

	assert!(
		Repopulated.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-gate" && Each.Kept >= 1
		})
	);

	assert!(Hosted::Stage::Cache::Manager_Of(Root).Entries().iter().any(
		|Each| {
			Each.Namespace == "maintain-gate" && Each.Name == "Keep_Gate"
		}
	));

	assert!(Repopulated.Invalidated >= 1);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		5
	);

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
