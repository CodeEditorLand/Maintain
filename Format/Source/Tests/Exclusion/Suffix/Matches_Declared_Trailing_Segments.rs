//! # Format::Tests::Exclusion::Suffix::Matches_Declared_Trailing_Segments: Assert the walk suffix predicate matches declared trailing segment lists.

/// Assert every declared suffix matches itself and at any prefix, while a
/// longer path below it and an empty path do not.
#[test]
fn Matches_Declared_Trailing_Segments() {
	let Parts = |Each: &[&str]| -> Vec<String> {
		Each.iter().map(|Name| (*Name).to_string()).collect()
	};

	for Rule in crate::Exclusion::Source::Rules() {
		for Each in Rule.Suffix {
			let Declared: Vec<String> =
				Each.iter().map(|Name| (*Name).to_string()).collect();

			assert!(
				crate::Exclusion::Suffix::Fn(&Declared),
				"a declared suffix matches itself"
			);

			let mut Nested =
				vec![String::from("Element"), String::from("Source")];

			Nested.extend(Declared.iter().cloned());

			assert!(
				crate::Exclusion::Suffix::Fn(&Nested),
				"a declared suffix matches at any prefix"
			);
		}
	}

	assert!(crate::Exclusion::Suffix::Fn(&Parts(&[
		"Element",
		"Documentation",
		"Rust",
		"doc"
	])));

	assert!(
		!crate::Exclusion::Suffix::Fn(&Parts(&[
			"Element",
			"Documentation",
			"Rust",
			"doc",
			"Source"
		])),
		"a path below the suffix is not pruned by it"
	);

	assert!(!crate::Exclusion::Suffix::Fn(&Parts(&[
		"Documentation",
		"Rust"
	])));

	assert!(!crate::Exclusion::Suffix::Fn(&[]));
}
