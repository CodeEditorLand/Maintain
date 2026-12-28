//! # Test::Census::Census::Census_Groups_Substrate_Crates: Assert `By_Crate` includes the crates below `Substrate/*`.

/// Assert `By_Crate` includes the crates below `Substrate/*`.
#[test]
fn Fn() {

	let Path = crate::Support::Temp_Tree::Fn("substrate");

	fs::create_dir_all(Path.join("Substrate/Bar")).unwrap();

	fs::write(
		Path.join("Substrate/Bar/Cargo.toml"),

		"[package]\nname = \"Bar\"\n",
	)
	.unwrap();

	fs::write(Path.join("Substrate/Bar/Lib.rs"), "pub fn One() {}\n").unwrap();

	let Rows = Census::By_Crate::Fn(&Path).expect("by crate");

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].0, "Substrate/Bar");

	assert_eq!(Rows[0].1.Files, 1);

	assert_eq!(Rows[0].1.Lines, 1);

	let _ = fs::remove_dir_all(&Path);
}

use std::{fs, path::PathBuf};

use LibraryMaintain::Census;
