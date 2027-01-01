//! # Test::Census::Census::Census_Counts_Rust_Files_And_Tokens: Assert the census counts two files, three lines and one of each token.

/// Assert the census counts two files, three lines and one of each token.
#[test]
fn Census_Counts_Rust_Files_And_Tokens() {

	let Path = crate::Support::Temp_Tree::Fn("counts");

	let Report = Census::Fn::Fn(&Path).expect("census");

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

use std::fs;

use ::Census;
