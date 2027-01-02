//! # Test::TestImpact::Shard::ShardPartitionsAreDeterministicAndMemoryBounded: Shard partitions are deterministic and memory bounded.

/// Shard partitions are deterministic and memory bounded.
#[test]
fn ShardPartitionsAreDeterministicAndMemoryBounded() {
	let _Serial = Serial::Fn();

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
			Kind: Kind::Rust,

			Name: String::from("rust:Maintain:Gate"),

			Path: String::from("Element/Maintain/Test/Gate.rs"),

			Package: String::from("Element/Maintain"),

			Package_Name: String::from("Maintain"),

			Target: String::from("Gate"),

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

			Filters: Vec::new(),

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

	let First = LibraryMaintain::Test::Shard::Groups(&Plan);

	let Second = LibraryMaintain::Test::Shard::Groups(&Plan);

	assert_eq!(First, Second);

	let Names: Vec<String> = First
		.iter()
		.flat_map(|(_, Members)| Members.iter().map(|Each| Each.Name.clone()))
		.collect();

	assert_eq!(Names.len(), 3);

	assert!(Names.iter().any(|Each| Each == "rust:Maintain:Validate"));

	assert!(Names.iter().any(|Each| Each == "rust:Maintain:Gate"));

	assert!(Names.iter().any(|Each| {
		Each == "vitest:Element/Common/tests/SessionScope.test.ts"
	}));

	let Two_Gib = Hosted::Execution::Worker::Resources {
		Parallelism: 16,

		Available_Memory_Bytes: Some(2 * 1024 * 1024 * 1024),
	};

	assert_eq!(LibraryMaintain::Test::Shard::Resolve(Two_Gib, None), 1);

	let Eight_Gib = Hosted::Execution::Worker::Resources {
		Parallelism: 16,

		Available_Memory_Bytes: Some(8 * 1024 * 1024 * 1024),
	};

	assert_eq!(LibraryMaintain::Test::Shard::Resolve(Eight_Gib, None), 4);

	assert_eq!(LibraryMaintain::Test::Shard::Resolve(Eight_Gib, Some(2)), 2);

	assert!(LibraryMaintain::Test::Shard::Workers() >= 1);
}

use LibraryMaintain::Test::Impact::{Kind, Mode, Plan, Suite};

use TestSupport::Serial;
