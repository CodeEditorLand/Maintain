//! # Test::TestImpact::Cache::Typecheck_Cache_Invalidates_On_Script_And_Tsconfig_Change: Typecheck cache invalidates on script and tsconfig changes.

/// Typecheck cache invalidates on script and tsconfig changes.
#[test]
fn Typecheck_Cache_Invalidates_On_Script_And_Tsconfig_Change() {
	let _Serial = Serial::Fn();

	let Temp = Temp("typecheck");

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/tsconfig.json",
		"{\"compilerOptions\":{}}\n",
	);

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

	let File = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",
		"Element/Common/Source/Clock.ts",
	);

	assert!(!Impact::Cached(Root, &File, false));

	assert!(Impact::Record(Root, &File, false));

	assert!(Impact::Cached(Root, &File, false));

	// tsconfig project digest change invalidates the cached typecheck.
	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/tsconfig.json",
		"{\"compilerOptions\":{\"strict\":true}}\n",
	);

	assert!(!Impact::Cached(Root, &File, false));

	assert!(Impact::Record(Root, &File, false));

	assert!(Impact::Cached(Root, &File, false));

	// Script file change invalidates the cached typecheck.
	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Clock.ts",
		"export const clock = 2;\n",
	);

	assert!(!Impact::Cached(Root, &File, false));

	assert!(Impact::Record(Root, &File, false));

	assert!(Impact::Cached(Root, &File, false));

	// Another file in the owner tree invalidates through the owner digest.
	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Other.ts",
		"export const other = 2;\n",
	);

	assert!(!Impact::Cached(Root, &File, false));

	assert!(Impact::Record(Root, &File, false));

	assert!(Impact::Cached(Root, &File, false));

	// Project suite: changing tsconfig invalidates it too.
	let Project =
		TypeScript_Suite("ts-project:Element/Common", "Element/Common");

	assert!(!Impact::Cached(Root, &Project, false));

	assert!(Impact::Record(Root, &Project, false));

	assert!(Impact::Cached(Root, &Project, false));

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/tsconfig.json",
		"{\"compilerOptions\":{\"strict\":false}}\n",
	);

	assert!(!Impact::Cached(Root, &Project, false));

	// A script under a package without tsconfig is cacheable and adding a
	// tsconfig invalidates it.
	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Other/Source/Thing.ts",
		"export const thing = 1;\n",
	);

	let Bare = Suite {
		Package: String::from("Element/Other"),

		..TypeScript_Suite(
			"ts:Element/Other/Source/Thing.ts",
			"Element/Other/Source/Thing.ts",
		)
	};

	assert!(!Impact::Cached(Root, &Bare, false));

	assert!(Impact::Record(Root, &Bare, false));

	assert!(Impact::Cached(Root, &Bare, false));

	Scratch::Write::Fn(&Temp.Root, "Element/Other/tsconfig.json", "{}\n");

	assert!(!Impact::Cached(Root, &Bare, false));
}

use LibraryMaintain::Test::Impact::{self, Suite};

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
