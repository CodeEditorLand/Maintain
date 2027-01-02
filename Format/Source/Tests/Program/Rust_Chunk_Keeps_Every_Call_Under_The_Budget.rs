//! # Format::Tests::Program::Rust_Chunk_Keeps_Every_Call_Under_The_Budget: Assert the Rust chunker keeps every call under its path budget and never drops a path.

/// Assert a path larger than the budget still lands in its own call, small
/// paths stay together in input order, and no paths means no calls.
#[test]
fn Rust_Chunk_Keeps_Every_Call_Under_The_Budget() {
	let Budget = crate::Program::Rust::Budget::Const;

	let Long = PathBuf::from("A".repeat(Budget));

	let Short = PathBuf::from("Source/File.rs");

	let Calls = crate::Program::Rust::Chunk::Fn(&[Long.clone(), Short.clone()]);

	assert_eq!(
		Calls.len(),
		2,
		"a path over the budget closes its call before the next path"
	);

	assert_eq!(Calls[0], vec![Long.clone()]);

	assert_eq!(Calls[1], vec![Short.clone()]);

	let Used: usize = Calls[1]
		.iter()
		.map(|At| At.display().to_string().len() + 3)
		.sum();

	assert!(Used <= Budget, "the next call stays inside the budget");

	assert!(
		crate::Program::Rust::Chunk::Fn(&[]).is_empty(),
		"no paths means no calls"
	);

	let Small: Vec<PathBuf> = (0..4)
		.map(|Index| PathBuf::from(format!("Source/File{Index}.rs")))
		.collect();

	let Together = crate::Program::Rust::Chunk::Fn(&Small);

	assert_eq!(Together.len(), 1, "small paths fit in one call");

	assert_eq!(Together[0], Small, "every path stays in input order");
}

use std::path::PathBuf;
