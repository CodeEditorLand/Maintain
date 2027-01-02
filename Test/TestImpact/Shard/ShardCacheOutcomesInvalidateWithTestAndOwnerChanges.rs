//! # Test::TestImpact::Shard::ShardCacheOutcomesInvalidateWithTestAndOwnerChanges: Shard cache outcomes invalidate with test and owner changes.

/// Shard cache outcomes invalidate with test and owner changes.
#[test]
fn ShardCacheOutcomesInvalidateWithTestAndOwnerChanges() {
	let _Serial = Serial::Fn();

	let Temp = Temp("shard-cache");

	Write_Manifests(&Temp);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Maintain/Test/Validate.rs",
		"// fixture one\n",
	);

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = Suite {
		Kind: Kind::Rust,

		Name: String::from("rust:Maintain:Validate"),

		Path: String::from("Element/Maintain/Test/Validate.rs"),

		Package: String::from("Element/Maintain"),

		Package_Name: String::from("Maintain"),

		Target: String::from("Validate"),

		Filters: Vec::new(),

		Negative_Controls: false,

		Reasons: Vec::new(),
	};

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Maintain/Test/Validate.rs",
		"// fixture two\n",
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	assert!(Impact::Cached(Root, &Suite, false));

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Maintain/Test/Other.rs",
		"// owner tree change\n",
	);

	assert!(!Impact::Cached(Root, &Suite, false));
}

use LibraryMaintain::Test::Impact::{self, Kind, Suite};

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::Write_Manifests::Fn as Write_Manifests;
