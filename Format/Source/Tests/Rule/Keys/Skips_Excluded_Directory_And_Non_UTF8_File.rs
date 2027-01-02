//! # Format::Tests::Rule::Keys::Skips_Excluded_Directory_And_Non_UTF8_File: Assert the key sort skips an excluded path before reading and skips a file that is not UTF-8.

/// Assert a path under an excluded directory is skipped without being read and
/// a file that is not UTF-8 is skipped after the read.
#[test]
fn Skips_Excluded_Directory_And_Non_UTF8_File() {
	let Excluded = crate::Target::Struct {
		Path: Path::new("Generated").join("Example.rs"),

		Kind: crate::Kind::FormatKindEnum::Rust,
	};

	let Skipped = crate::Rule::Keys::Rust::Fn(&Excluded)
		.expect("an excluded path is classified without being read");

	assert!(
		Skipped.Skipped && !Skipped.Changed,
		"a path under an excluded directory is skipped before the read"
	);

	assert_eq!(Skipped.Path, Excluded.Path);

	let Root = std::env::temp_dir().join(format!(
		"Maintain-Format-Tests-Keys-Skip-{}",
		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	let At = Root.join("Source").join("Binary.rs");

	std::fs::create_dir_all(At.parent().expect("the fixture parent"))
		.expect("the fixture directory is created");

	let Bytes = vec![0xFFu8, 0xFE];

	std::fs::write(&At, &Bytes).expect("the non-text fixture is written");

	let Target = crate::Target::Struct {
		Path: At.clone(),

		Kind: crate::Kind::FormatKindEnum::Rust,
	};

	let Skipped = crate::Rule::Keys::Rust::Fn(&Target)
		.expect("a non-text file is classified");

	assert!(
		Skipped.Skipped && !Skipped.Changed,
		"a file that is not UTF-8 is skipped"
	);

	assert_eq!(
		std::fs::read(&At).expect("the non-text fixture is read"),
		Bytes
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::Path;
