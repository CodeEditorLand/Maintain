//! # LibraryMaintain::Test::Format::Program: the rustfmt chunker keeps every call under the spawn limit
//!
//! ## Contract
//!
//! - `Format::Program::Rust::Chunk::Fn(&Paths) -> Vec<Vec<PathBuf>>`: over 200
//!   absolute paths whose quoted arguments exceed the Windows 32,767-character
//!   command line, returns more than one call and keeps every path in input
//!   order.
//! - `MUST` keep each call's quoted path characters inside `Budget::Const`
//!   (mechanism: summing each path's display length plus its quotes and
//!   separating space).
//! - `MUST` leave the budget enough headroom that the resolved program path,
//!   the fixed flags and the terminating NUL stay inside 32,767 characters
//!   (mechanism: `Budget::Const + Overhead <= 32767`).
//!
//! ## Limits
//!
//! - Proves the chunker's arithmetic, not the spawn: it does not run `rustfmt`
//!   or `cargo fmt`, so the test needs neither on the search path.
//! - Uses synthetic paths under one fixed root; it does not walk a real tree.
//!
//! Because: a fixed batch of 200 files overflowed the Windows command line once
//! the tree's deep paths pushed it past 32,767 characters.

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

/// Assert the chunker splits a 200-path batch that would overflow Windows'
/// command line and keeps every path in order under the budget.
#[test]
fn Chunk_Keeps_Every_Call_Under_The_Command_Line_Limit() {
	let Paths:Vec<PathBuf> = (0..200)
		.map(|Index| {
			PathBuf::from(format!(
				"C:\\Users\\Nikola\\Land\\{}\\File{:03}.rs",
				"Segment".repeat(20),
				Index
			))
		})
		.collect();

	let Calls = Chunk::Fn(&Paths);

	let Flat:Vec<PathBuf> = Calls.iter().flatten().cloned().collect();

	assert_eq!(Flat, Paths, "every path is handed over once, in order");

	let Total:usize =
		Paths.iter().map(|At| At.display().to_string().len() + 3).sum();

	assert!(
		Total > 32767,
		"the fixture's 200 paths overflow the old fixed batch"
	);

	assert!(
		Calls.len() > 1,
		"the overflowing batch is split into more than one call"
	);

	assert!(
		Budget::Const + Overhead <= 32767,
		"the budget leaves room for the program path, flags and NUL"
	);

	for Call in Calls.iter() {
		let Used:usize =
			Call.iter().map(|At| At.display().to_string().len() + 3).sum();

		assert!(
			Used <= Budget::Const,
			"a call's quoted paths stay inside the budget"
		);
	}
}

use std::path::PathBuf;

use LibraryMaintain::Format::Program::Rust::{Budget, Chunk};

/// Characters the resolved program path, the fixed flags and the terminating
/// NUL add to one call; `Budget::Const`'s headroom covers more than this.
const Overhead:usize = 500;
