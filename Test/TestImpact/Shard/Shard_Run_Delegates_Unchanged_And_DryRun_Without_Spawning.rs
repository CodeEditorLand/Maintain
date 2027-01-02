//! # Test::TestImpact::Shard::Shard_Run_Delegates_Unchanged_And_DryRun_Without_Spawning: Shard run delegates unchanged and dry-run plans without spawning.

/// Shard run delegates unchanged and dry-run plans without spawning.
#[test]
fn Shard_Run_Delegates_Unchanged_And_DryRun_Without_Spawning() {
	let _Serial = Serial::Fn();

	let Root = Path::new(".");

	let Empty = Plan {
		Mode: Mode::Unchanged,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Unchanged =
		LibraryMaintain::Test::Shard::Run(Root, &Empty, false, false)
			.expect("unchanged shard run");

	assert_eq!(
		Unchanged,
		Summary { Selected: 0, Passed: 0, Cached: 0, Failed: 0 }
	);

	let Suites = vec![
		Suite {
			Kind: Kind::Rust,

			Name: String::from("rust:Maintain:Validate"),

			Path: String::from("Element/Maintain/Test/Validate.rs"),

			Package: String::from("Element/Maintain"),

			Package_Name: String::from("Maintain"),

			Target: String::from("Validate"),

			Filters: Vec::new(),

			Negative_Controls: false,

			Reasons: Vec::new(),
		},
		Suite {
			Kind: Kind::Vitest,

			Name: String::from(
				"vitest:Element/Common/tests/SessionScope.test.ts",
			),

			Path: String::from("Element/Common/tests/SessionScope.test.ts"),

			Package: String::from("Element/Common"),

			Package_Name: String::new(),

			Target: String::new(),

			Filters: vec![String::from(
				"two restarts leave no stale handles, providers or terminal owners",
			)],

			Negative_Controls: false,

			Reasons: Vec::new(),
		},
	];

	let Plan = Plan {
		Mode: Mode::Selected,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites,

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Dry = LibraryMaintain::Test::Shard::Run(Root, &Plan, false, true)
		.expect("dry-run shard run");

	assert_eq!(Dry, Summary { Selected: 2, Passed: 2, Cached: 0, Failed: 0 });
}

use std::path::Path;

use LibraryMaintain::Test::Impact::{Kind, Mode, Plan, Suite, Summary};

use TestSupport::Serial;
