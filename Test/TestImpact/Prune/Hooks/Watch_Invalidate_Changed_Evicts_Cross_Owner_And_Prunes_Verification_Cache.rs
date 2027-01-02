//! # Test::TestImpact::Prune::Hooks::Watch_Invalidate_Changed_Evicts_Cross_Owner_And_Prunes_Verification_Cache: Watch invalidate changed evicts cross-owner rows and prunes the verification cache.

/// Watch invalidate changed evicts cross-owner rows and prunes the verification cache.
#[test]
fn Watch_Invalidate_Changed_Evicts_Cross_Owner_And_Prunes_Verification_Cache() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("watch-cache-invalidate");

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

	assert_eq!(
		LibraryMaintain::Build::Watch::Invalidate_Changed(
			Root,
			&[String::from("Element/Common/Source/A.ts")],
		),
		0
	);

	assert!(Impact::Cached(Root, &Suite, false));

	assert!(
		LibraryMaintain::Build::Watch::Invalidate_Changed(
			Root,
			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs",
			)],
		) >= 1
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	let Report = LibraryMaintain::Build::Watch::Prune_Verification_Cache(Root);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Kept >= 1);

	assert!(Impact::Cached(Root, &Suite, false));

	std::fs::remove_file(Root.join("Element/Common/Source/A.ts"))
		.expect("remove suite file");

	let Pruned = LibraryMaintain::Build::Watch::Prune_Verification_Cache(Root);

	assert!(Pruned.Pruned >= 1);

	assert!(!Impact::Cached(Root, &Suite, false));

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
