//! # Format::Tests::Exclusion::Vendored::Requires_The_Second_Dependency_And_A_Child: Assert the vendored predicate needs the second dependency segment and a path below it.

/// Assert only a path below the second `Dependency` segment is inside a
/// vendored fork.
#[test]
fn Requires_The_Second_Dependency_And_A_Child() {
	let Parts = |Each: &[&str]| -> Vec<String> {
		Each.iter().map(|Name| (*Name).to_string()).collect()
	};

	assert!(crate::Exclusion::Vendored::Fn(&Parts(&[
		"Dependency",
		"Microsoft",
		"Dependency",
		"Editor",
		"Source",
		"Main.rs"
	])));

	assert!(crate::Exclusion::Vendored::Fn(&Parts(&[
		"Dependency",
		"Vendor",
		"Dependency",
		"Fork",
		"src"
	])));

	assert!(
		!crate::Exclusion::Vendored::Fn(&Parts(&[
			"Dependency",
			"Microsoft",
			"Dependency",
			"Editor"
		])),
		"a file sitting at the fork segment is kept"
	);

	assert!(
		!crate::Exclusion::Vendored::Fn(&Parts(&[
			"Dependency",
			"Microsoft",
			"Dependency"
		])),
		"the second dependency with no child is kept"
	);

	assert!(
		!crate::Exclusion::Vendored::Fn(&Parts(&[
			"Dependency",
			"Microsoft",
			"Source",
			"Main.rs"
		])),
		"one dependency wrapper is not a fork"
	);

	assert!(!crate::Exclusion::Vendored::Fn(&Parts(&[])));
}
