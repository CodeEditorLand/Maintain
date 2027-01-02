//! # Format::Tests::Model::Show::Tallies_Targets_By_Pass: Assert the tally counts only the targets of the asked pass.

/// Assert the tally counts every target whose kind is the given pass.
#[test]
fn Tallies_Targets_By_Pass() {
	let Targets = vec![
		crate::Target::Struct {
			Path: PathBuf::from("Source/A.rs"),

			Kind: crate::Kind::FormatKindEnum::Rust,
		},
		crate::Target::Struct {
			Path: PathBuf::from("Source/A.rs"),

			Kind: crate::Kind::FormatKindEnum::Dos2Unix,
		},
		crate::Target::Struct {
			Path: PathBuf::from("Source/B.rs"),

			Kind: crate::Kind::FormatKindEnum::Rust,
		},
		crate::Target::Struct {
			Path: PathBuf::from("Source/Readme.md"),

			Kind: crate::Kind::FormatKindEnum::Markdown,
		},
	];

	assert_eq!(
		crate::Model::Show::Tally::Fn(
			&Targets,
			crate::Kind::FormatKindEnum::Rust
		),
		2
	);

	assert_eq!(
		crate::Model::Show::Tally::Fn(
			&Targets,
			crate::Kind::FormatKindEnum::Dos2Unix
		),
		1
	);

	assert_eq!(
		crate::Model::Show::Tally::Fn(
			&Targets,
			crate::Kind::FormatKindEnum::Markdown
		),
		1
	);

	assert_eq!(
		crate::Model::Show::Tally::Fn(
			&Targets,
			crate::Kind::FormatKindEnum::Shell
		),
		0
	);

	assert_eq!(
		crate::Model::Show::Tally::Fn(
			&Targets,
			crate::Kind::FormatKindEnum::Prettier
		),
		0
	);

	assert_eq!(
		crate::Model::Show::Tally::Fn(
			&Targets,
			crate::Kind::FormatKindEnum::Python
		),
		0
	);
}

use std::path::PathBuf;
