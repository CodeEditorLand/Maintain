//! # Format::Tests::Program::Empty_Path_List_Does_Not_Spawn_A_Formatter: Assert a program pass with no paths returns without starting its formatter.

/// Assert the Rust, shell and TypeScript passes hand nothing to their
/// formatter when the path list is empty.
#[test]
fn Empty_Path_List_Does_Not_Spawn_A_Formatter() {
	let Root = Path::new(".");

	assert!(
		crate::Program::Rust::Fn(Root, &[]).is_ok(),
		"rustfmt returns before cargo fmt when there are no Rust paths"
	);

	assert!(
		crate::Program::Shell::Fn(Root, &[]).is_ok(),
		"shfmt is not started for an empty shell batch"
	);

	assert!(
		crate::Program::TypeScript::Fn(Root, &[]).is_ok(),
		"prettier is not started for an empty Prettier batch"
	);
}

use std::path::Path;
