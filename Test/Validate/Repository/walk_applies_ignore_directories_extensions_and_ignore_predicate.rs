//! # Test::Validate::Repository::walk_applies_ignore_directories_extensions_and_ignore_predicate: Walk applies ignore directories extensions and ignore predicate.

/// Walk applies ignore directories extensions and ignore predicate.
#[test]
fn walk_applies_ignore_directories_extensions_and_ignore_predicate() {
	let Root = TestSupport::Scratch::Dir::Fn("land-validate", "walk");

	let Cleanup = || {
		let _ = std::fs::remove_dir_all(&Root);
	};

	Cleanup();

	std::fs::create_dir_all(Root.join("Source/Nested")).expect("mkdir");

	std::fs::create_dir_all(Root.join("Target")).expect("mkdir");

	std::fs::write(Root.join("Source/Keep.rs"), "fn main() {}").expect("write");

	std::fs::write(Root.join("Source/Nested/Tests.rs"), "").expect("write");

	std::fs::write(Root.join("Source/Nested/Also.rs"), "").expect("write");

	std::fs::write(Root.join("Source/Skip.ts"), "").expect("write");

	std::fs::write(Root.join("Target/Ignored.rs"), "").expect("write");

	let Ignore = |Name: &str| Name == "Tests.rs";

	let Walk_Options = Repository::Walk_Options {
		Extensions: Some(&[".rs"]),

		Ignore_Directories: &["Target"],

		Ignore_File: Some(&Ignore),

		Max_Bytes: None,
	};

	let Found: Vec<String> =
		Repository::Walk(&Root.join("Source"), &Walk_Options)
			.iter()
			.map(|Each| Repository::Relative_To(&Root, Each))
			.collect();

	Cleanup();

	let mut Sorted = Found;

	Sorted.sort();

	assert_eq!(
		Sorted,
		vec![
			String::from("Source/Keep.rs"),
			String::from("Source/Nested/Also.rs")
		]
	);
}

use ::ValidateModel::Repository;
