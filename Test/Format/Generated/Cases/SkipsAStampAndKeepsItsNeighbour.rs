//! # Test::Format::Generated::Cases::SkipsAStampAndKeepsItsNeighbour: assert the walk keeps the hand-written files and drops both stamped projections, comparing target paths as a set

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Format::{
	Context::{Generated, Tree},
	Kind,
};

/// Assert the walk keeps the hand-written files and drops both stamped
/// projections, comparing target paths as a set.
#[test]
fn SkipsAStampAndKeepsItsNeighbour() {
	let Root = crate::Support::Fixture::Fn("Walk");

	let Targets = Tree::Fn(&Root).expect("the fixture is walked");

	let mut Paths:Vec<String> =
		Targets.iter().map(|Each| crate::Support::Relative::Fn(&Root, &Each.Path)).collect();

	Paths.sort();

	Paths.dedup();

	assert_eq!(
		Paths,
		vec![
			"Model/Handwritten.md".to_string(),
			"Module.rs".to_string(),
			"Script/Up.sh".to_string(),
		],
		"the walk keeps the hand-written file and drops the two stamps"
	);

	assert!(
		Targets.iter().any(|Each| {
			crate::Support::Relative::Fn(&Root, &Each.Path) == "Model/Handwritten.md"
				&& Each.Kind == Kind::FormatKindEnum::Markdown
		}),
		"a hand-written Markdown file in a `Model` directory is still a target"
	);

	assert!(
		!Targets
			.iter()
			.any(|Each| crate::Support::Relative::Fn(&Root, &Each.Path) == "Model/Changes.md"),
		"a projection is not a target of the line-ending rule either: its \
		 bytes are the digest a gate compares"
	);

	let _ = fs::remove_dir_all(&Root);
}
