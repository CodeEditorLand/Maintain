//! # Format::Tests::Context::Tree::Pairs_Each_File_With_Its_Passes: Assert the walk prunes excluded trees, drops a stamp, and pairs each kept file with its passes.

/// Assert the walk keeps only hand-written files and pairs every one with its
/// pass, adding the Markdown and line-ending passes beside the owning pass.
#[test]
fn Pairs_Each_File_With_Its_Passes() {
	let Root = std::env::temp_dir().join(format!(
		"Maintain-Format-Tests-Tree-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("the temporary fixture directory is created");

	let Write = |Relative: &str, Text: &str| {
		let At = Root.join(Relative);

		match At.parent() {
			Some(Parent) => {
				std::fs::create_dir_all(Parent)
					.expect("the fixture directory is created");
			},

			None => {},
		}

		std::fs::write(&At, Text).expect("the fixture file is written");
	};

	Write("Source/Main.rs", "fn Main() {}\n");

	Write("Source/Readme.md", "# Title\n\nA note.\n");

	Write(
		"Source/Stamp.rs",
		"// Code generated. DO NOT EDIT.\npub fn Fn() {}\n",
	);

	Write("Target/Output.rs", "pub fn Fn() {}\n");

	Write(
		"Dependency/Vendor/Dependency/Fork/File.rs",
		"pub fn Fn() {}\n",
	);

	let Targets =
		crate::Context::Tree::Fn(&Root).expect("the fixture tree is walked");

	let Relative = |At: &Path| {
		At.strip_prefix(&Root)
			.expect("the target is under the fixture root")
			.to_string_lossy()
			.replace('\\', "/")
	};

	let Seen: Vec<(String, crate::Kind::FormatKindEnum)> = Targets
		.iter()
		.map(|Each| (Relative(&Each.Path), Each.Kind))
		.collect();

	assert_eq!(
		Seen,
		vec![
			(
				String::from("Source/Main.rs"),
				crate::Kind::FormatKindEnum::Rust
			),
			(
				String::from("Source/Main.rs"),
				crate::Kind::FormatKindEnum::Dos2Unix
			),
			(
				String::from("Source/Readme.md"),
				crate::Kind::FormatKindEnum::Prettier
			),
			(
				String::from("Source/Readme.md"),
				crate::Kind::FormatKindEnum::Markdown
			),
			(
				String::from("Source/Readme.md"),
				crate::Kind::FormatKindEnum::Dos2Unix
			),
		],
		"the walk keeps only the hand-written files and pairs each with its passes"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::Path;
