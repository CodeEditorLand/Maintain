//! # Test::TestImpact::Bypass::Emit::Emit_Process_Bypass_Clears_Sample_Prune_Without_Mutating_Snapshot: Emit process bypass clears the sample prune without mutating the snapshot.

/// Emit process bypass clears the sample prune without mutating the snapshot.
#[test]
fn Emit_Process_Bypass_Clears_Sample_Prune_Without_Mutating_Snapshot() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("process-bypass-prune");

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

	let Pruned = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Pruned);

	let Bypass =
		LibraryMaintain::Performance::Metrics::Emit::Process::With_Bypass(
			Root, None, None, true,
		)
		.expect("bypass process emit");

	assert!(Bypass.Verification_Prune.is_none());

	assert!(Bypass.Package_Prune.is_none());

	assert_eq!(
		Incremental::Last_Prune().expect("process snapshot retained"),
		Pruned
	);

	let Normal =
		LibraryMaintain::Performance::Metrics::Emit::Process::Fn(Root, None, None)
			.expect("normal process emit");

	assert_eq!(Normal.Verification_Prune.as_ref(), Some(&Pruned));

	assert_eq!(Incremental::Last_Prune().expect("snapshot retained"), Pruned);

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
