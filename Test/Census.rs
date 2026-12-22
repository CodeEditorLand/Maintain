//! # LibraryMaintain::Test::Census: census counts over a fixture tree
//!
//! ## Contract
//!
//! - `Census_Counts_Rust_Files_And_Tokens`: assert `Census::Fn` counts two Rust
//!   files, three lines and one of each panic-prone token while ignoring
//!   `Target` and non-Rust files.
//! - `Census_Groups_By_Crate`: assert `Census::By_Crate` reports one row for
//!   the single fixture crate with its file and line counts.
//! - `Census_Groups_Substrate_Crates`: assert `Census::By_Crate` also reports
//!   crates below `Substrate/*` beside the Element crates.
//! - `Census_Refuses_A_Missing_Root`: assert `Census::Fn` returns `Err` for a
//!   root that does not exist.
//! - Refuses a wrong count or a missing-root `Ok` (mechanism: `assert_eq!` and
//!   `assert!`).
//!
//! ## Limits
//!
//! - Builds a temporary fixture under the system temp directory and removes it
//!   after each test; it does not measure the real tree.
//!
//! Test harness: `Temp_Tree` is the shared fixture builder for the three
//! tests.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{fs, path::PathBuf};

use LibraryMaintain::Census;

/// Create a scratch tree with two Rust files, an ignored `Target` file and a
/// non-Rust file.
fn Temp_Tree(Name:&str) -> PathBuf {
	let Path = std::env::temp_dir()
		.join(format!("land-census-{Name}-{}", std::process::id()));

	let _ = fs::remove_dir_all(&Path);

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

/// Assert the census counts two files, three lines and one of each token.
#[test]
fn Census_Counts_Rust_Files_And_Tokens() {
	let Path = Temp_Tree("counts");

	let Report = Census::Fn(&Path).expect("census");

	assert_eq!(Report.Files, 2);

	assert_eq!(Report.Lines, 3);

	assert_eq!(Report.Tests, 1);

	assert_eq!(Report.Unwraps, 1);

	assert_eq!(Report.Expects, 1);

	assert_eq!(Report.Panics, 1);

	assert_eq!(Report.Unreachables, 1);

	assert_eq!(Report.Todos, 1);

	assert_eq!(Report.Unimplementeds, 1);

	let _ = fs::remove_dir_all(&Path);
}

/// Assert `By_Crate` reports one row with the fixture crate's counts.
#[test]
fn Census_Groups_By_Crate() {
	let Path = Temp_Tree("crates");

	fs::create_dir_all(Path.join("Element/Foo")).unwrap();

	fs::write(
		Path.join("Element/Foo/Cargo.toml"),
		"[package]\nname = \"Foo\"\n",
	)
	.unwrap();

	fs::write(Path.join("Element/Foo/Lib.rs"), "pub fn One() {}\n").unwrap();

	let Rows = Census::By_Crate(&Path).expect("by crate");

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].0, "Element/Foo");

	assert_eq!(Rows[0].1.Files, 1);

	assert_eq!(Rows[0].1.Lines, 1);

	let _ = fs::remove_dir_all(&Path);
}

/// Assert `Census::Fn` returns `Err` when the root does not exist.
#[test]
fn Census_Refuses_A_Missing_Root() {
	assert!(
		Census::Fn(&std::env::temp_dir().join("land-census-missing-root"))
			.is_err()
	);
}

/// Assert `By_Crate` includes the crates below `Substrate/*`.
#[test]
fn Census_Groups_Substrate_Crates() {
	let Path = Temp_Tree("substrate");

	fs::create_dir_all(Path.join("Substrate/Bar")).unwrap();

	fs::write(
		Path.join("Substrate/Bar/Cargo.toml"),
		"[package]\nname = \"Bar\"\n",
	)
	.unwrap();

	fs::write(Path.join("Substrate/Bar/Lib.rs"), "pub fn One() {}\n").unwrap();

	let Rows = Census::By_Crate(&Path).expect("by crate");

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].0, "Substrate/Bar");

	assert_eq!(Rows[0].1.Files, 1);

	assert_eq!(Rows[0].1.Lines, 1);

	let _ = fs::remove_dir_all(&Path);
}
