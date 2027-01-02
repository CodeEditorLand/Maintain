//! # Format::Tests::Exclusion::Prune::Refuses_Declared_Directory_Names: Assert the walk prune predicate answers every declared name and no undeclared one.

/// Assert every prune name in the one descriptor is refused and an undeclared
/// name is kept.
#[test]
fn Refuses_Declared_Directory_Names() {
	let Declared: Vec<&str> = crate::Exclusion::Source::Rules()
		.iter()
		.flat_map(|Each| Each.Prune.iter().copied())
		.collect();

	assert!(!Declared.is_empty(), "the descriptor declares walk prune names");

	for Name in Declared {
		assert!(
			crate::Exclusion::Prune::Fn(Name),
			"{Name} is a declared prune name"
		);
	}

	assert!(
		!crate::Exclusion::Prune::Fn("Source"),
		"a source directory is kept"
	);

	assert!(
		!crate::Exclusion::Prune::Fn("HandWritten"),
		"an undeclared name is kept"
	);

	assert!(
		!crate::Exclusion::Prune::Fn("TARGET"),
		"the predicate compares the exact name"
	);
}
