//! # Test::Census::Support::Temp_Tree: create a scratch tree with two Rust files, an ignored `Target` file and a non-Rust file

/// Create a scratch tree with two Rust files, an ignored `Target` file and a
/// non-Rust file.
pub(crate) fn Fn(Name: &str) -> PathBuf {
	let Path = TestSupport::Scratch::Dir::Fn("land-census", Name);

	fs::create_dir_all(Path.join("Target")).unwrap();

	fs::write(
		Path.join("One.rs"),
		"#[test]\nfn One() { let _ = Some(1).unwrap(); }\n",
	)
	.unwrap();

	fs::write(
		Path.join("Two.rs"),
		"fn Two() { Some(1).expect(\"x\"); panic!(\"no\"); \
		 unreachable!(\"u\"); todo!(\"t\"); unimplemented!(\"i\"); }\n",
	)
	.unwrap();

	fs::write(Path.join("Target/Ignored.rs"), "#[test]\nfn Ignored() {}\n")
		.unwrap();

	fs::write(Path.join("Note.txt"), "#[test]\n").unwrap();

	Path
}

use std::{fs, path::PathBuf};

use ::Census;
