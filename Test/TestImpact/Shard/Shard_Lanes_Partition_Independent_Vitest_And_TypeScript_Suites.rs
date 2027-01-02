//! # Test::TestImpact::Shard::Shard_Lanes_Partition_Independent_Vitest_And_TypeScript_Suites: Shard lanes partition independent vitest and TypeScript suites.

/// Shard lanes partition independent vitest and TypeScript suites.
#[test]
fn Shard_Lanes_Partition_Independent_Vitest_And_TypeScript_Suites() {
	let _Serial = Serial::Fn();

	let Suite_Of = |Kind: Kind, Name: &str, Path: &str| {
		Suite {
			Kind,

			Name: Name.to_string(),

			Path: Path.to_string(),

			Package: match Kind == Kind::Rust {
				true => String::from("Element/Maintain"),

				false => String::from("Element/Common"),
			},

			Package_Name: match Kind == Kind::Rust {
				true => String::from("Maintain"),

				false => String::new(),
			},

			Target: String::new(),

			Filters: Vec::new(),

			Negative_Controls: false,

			Reasons: Vec::new(),
		}
	};

	let Plan = Plan {
		Mode: Mode::Selected,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: vec![
			Suite_Of(
				Kind::Rust,
				"rust:Maintain:Validate",
				"Element/Maintain/Test/Validate.rs",
			),
			Suite_Of(
				Kind::Vitest,
				"vitest:Element/Common/tests/A.test.ts",
				"Element/Common/tests/A.test.ts",
			),
			Suite_Of(
				Kind::Vitest,
				"vitest:Element/Common/tests/B.test.ts",
				"Element/Common/tests/B.test.ts",
			),
			Suite_Of(
				Kind::TypeScript,
				"ts:Element/Common/Source/C.ts",
				"Element/Common/Source/C.ts",
			),
			Suite_Of(
				Kind::TypeScript,
				"ts:Element/Common/Source/D.ts",
				"Element/Common/Source/D.ts",
			),
			Suite_Of(
				Kind::TypeScript,
				"ts:Element/Common/Source/E.ts",
				"Element/Common/Source/E.ts",
			),
		],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let First = LibraryMaintain::Test::Shard::Lanes(&Plan, 3);

	let Second = LibraryMaintain::Test::Shard::Lanes(&Plan, 3);

	assert_eq!(First, Second);

	assert!(First.len() <= 3);

	assert_eq!(First[0].0, "");

	assert_eq!(First[0].1.len(), 1);

	let mut Names: Vec<String> = First
		.iter()
		.flat_map(|(_, Members)| Members.iter().map(|Each| Each.Name.clone()))
		.collect();

	Names.sort();

	let mut Expected: Vec<String> =
		Plan.Suites.iter().map(|Each| Each.Name.clone()).collect();

	Expected.sort();

	assert_eq!(Names, Expected);

	for (Key, Members) in First.iter().skip(1) {
		assert!(Key.starts_with("lane:"));

		assert!(!Members.is_empty());

		assert!(Members.iter().all(|Each| Each.Kind != Kind::Rust));
	}
}

use LibraryMaintain::Test::Impact::{Kind, Mode, Plan, Suite};

use TestSupport::Serial;
