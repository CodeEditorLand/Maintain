//! # Test::TestImpact::Cache::Cached_Pass_Is_Reused_And_Input_Owner_Test_Digest_Changes_Invalidate: A cached pass is reused and input, owner, test and digest changes invalidate it.

/// A cached pass is reused and input, owner, test and digest changes invalidate it.
#[test]
fn Cached_Pass_Is_Reused_And_Input_Owner_Test_Digest_Changes_Invalidate() {
	let _Serial = Serial::Fn();

	let Temp = Temp("cache");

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

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",
		"Element/Common/Source/Clock.ts",
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	let Entries = Hosted::Stage::Cache::Manager_Of(Root).Entries();

	assert!(Entries.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Suite.Name
	}));

	// Test/input file change invalidates the cached pass.
	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Clock.ts",
		"export const clock = 2;\n",
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	// Owner tree change invalidates the cached pass.
	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Other.ts",
		"export const other = 2;\n",
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	// Test digest change (filters) invalidates the cached pass.
	let Filtered =
		Suite { Filters: vec![String::from("extra title")], ..Suite.clone() };

	assert!(!Impact::Cached(Root, &Filtered, false));

	// Configuration change (check mode) invalidates the cached pass.
	assert!(!Impact::Cached(Root, &Suite, true));
}

use LibraryMaintain::Test::Impact::{self, Suite};

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
