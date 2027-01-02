//! # Test::TestImpact::Bypass::Emit::Emit_Verification_Bypass_Wrappers_Clear_Sample_Prune_Without_Mutating_Snapshot: Emit verification bypass wrappers clear the sample prune without mutating the snapshot.

/// Emit verification bypass wrappers clear the sample prune without mutating the snapshot.
#[test]
fn Emit_Verification_Bypass_Wrappers_Clear_Sample_Prune_Without_Mutating_Snapshot()
 {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("metrics-bypass-prune");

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
		LibraryMaintain::Performance::Metrics::Emit::Verification::With_Bypass(
			Root, None, None, None, true,
		)
		.expect("bypass emit");

	assert!(Bypass.Verification_Prune.is_none());

	assert!(Bypass.Package_Prune.is_none());

	assert_eq!(
		Incremental::Last_Prune().expect("process snapshot retained"),
		Pruned
	);

	let Release = LibraryMaintain::Performance::Metrics::Emit::Verification::Fn(
		Root,
		None,
		Some(
			LibraryMaintain::Performance::Metrics::Selection::Test::Struct::default()
				.With_Release(true),
		),
		None,
	)
	.expect("release emit");

	assert!(Release.Verification_Prune.is_none());

	assert!(Release.Package_Prune.is_none());

	assert_eq!(
		Incremental::Last_Prune().expect("process snapshot retained"),
		Pruned
	);

	let mut Full =
		LibraryMaintain::Performance::Metrics::Selection::Test::Struct::default();

	Full.Full = true;

	let Full_Report = LibraryMaintain::Performance::Metrics::Emit::Verification::Fn(
		Root,
		None,
		Some(Full),
		None,
	)
	.expect("full emit");

	assert!(Full_Report.Verification_Prune.is_none());

	assert!(Full_Report.Package_Prune.is_none());

	assert_eq!(
		Incremental::Last_Prune().expect("process snapshot retained"),
		Pruned
	);

	let Normal = LibraryMaintain::Performance::Metrics::Emit::Verification::Fn(
		Root, None, None, None,
	)
	.expect("normal emit");

	assert_eq!(Normal.Verification_Prune.as_ref(), Some(&Pruned));

	assert_eq!(Incremental::Last_Prune().expect("snapshot retained"), Pruned);

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
