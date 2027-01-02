//! # Format::Tests::Rule::Blank::Skips_Excluded_Directories_And_Generated_Stems: Assert both blank rules skip excluded paths and generated stems before reading.

/// Assert the Rust and TypeScript blank rules skip a path under an excluded
/// directory and the TypeScript rule skips a generated stem without a read.
#[test]
fn Skips_Excluded_Directories_And_Generated_Stems() {
	let Rust = crate::Target::Struct {
		Path: Path::new("Generated").join("Example.rs"),

		Kind: crate::Kind::FormatKindEnum::Rust,
	};

	let Skipped = crate::Rule::Blank::Rust::Fn(&Rust)
		.expect("an excluded Rust path is classified without being read");

	assert!(
		Skipped.Skipped && !Skipped.Changed,
		"a Rust path under an excluded directory is skipped"
	);

	let TypeScript = crate::Target::Struct {
		Path: Path::new("Target").join("Example.ts"),

		Kind: crate::Kind::FormatKindEnum::Prettier,
	};

	let Skipped = crate::Rule::Blank::TypeScript::Fn(&TypeScript)
		.expect("an excluded TypeScript path is classified without being read")
		.expect("the extension is owned");

	assert!(
		Skipped.Skipped && !Skipped.Changed,
		"a TypeScript path under an excluded directory is skipped"
	);

	let Generated = crate::Target::Struct {
		Path: Path::new("Source").join("RoutesGenerated.ts"),

		Kind: crate::Kind::FormatKindEnum::Prettier,
	};

	let Skipped = crate::Rule::Blank::TypeScript::Fn(&Generated)
		.expect(
			"a generated-stem TypeScript path is classified without being read",
		)
		.expect("the extension is owned");

	assert!(
		Skipped.Skipped && !Skipped.Changed,
		"a generated stem is skipped before the read"
	);
}

use std::path::Path;
