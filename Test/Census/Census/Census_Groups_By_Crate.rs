//! # Test::Census::Census::Census_Groups_By_Crate: Assert `By_Crate` reports one row with the fixture crate's counts.

/// Assert `By_Crate` reports one row with the fixture crate's counts.
#[test]
fn Fn() {

	let Path = crate::Support::Temp_Tree::Fn("crates");

	fs::create_dir_all(Path.join("Element/Foo")).unwrap();

	fs::write(
		Path.join("Element/Foo/Cargo.toml"),

		"[package]\nname = \"Foo\"\n",
	)
	.unwrap();

	fs::write(Path.join("Element/Foo/Lib.rs"), "pub fn One() {}\n").unwrap();

	let Rows = Census::By_Crate::Fn(&Path).expect("by crate");

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].0, "Element/Foo");

	assert_eq!(Rows[0].1.Files, 1);

	assert_eq!(Rows[0].1.Lines, 1);

	let _ = fs::remove_dir_all(&Path);
}

use std::{fs, path::PathBuf};

use LibraryMaintain::Census;
