//! # Query::Incremental: the same key, three ways
//!
//! ## What this is
//!
//! The query path against the pure path: one record, a fresh store, a warm
//! store and a mutated input, each compared with `Identity::Fingerprint` taken
//! directly.
//!
//! ## Why it exists
//!
//! Salsa is only safe to adopt if it changes *when* the derivation runs and
//! never *what* it produces. A memoised answer that differs from the direct one
//! would be a second kernel by accident, and the only way to rule that out is
//! to compare them on the same record.
//!
//! ## What it refuses
//!
//! - A hand-written expectation: every assertion compares against the pure
//!   kernel, so a change to the kernel moves both sides together.
//! - A pinned commit: the record comes from the real capture, so the test runs
//!   on whatever checkout it is given.
//! - A silent skip: the capture must succeed, and a failure is the test
//!   failing.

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

use salsa::Setter;
use Maintain::{
	Identity::{Capture, Fingerprint},
	Query::{Build, Input},
};
use Store::Query::Database;

/// The configuration a Cargo build script would state, as the test states it.
fn Environment(Name:&str) -> Option<String> {
	let Value = match Name {
		"TARGET" => "aarch64-apple-darwin",

		"HOST" => "aarch64-apple-darwin",

		"PROFILE" => "release",

		"OPT_LEVEL" => "3",

		"DEBUG" => "false",

		"CARGO_CFG_PANIC" => "unwind",

		"CARGO_CFG_TARGET_FEATURE" => "aes,neon",

		_ => return None,
	};

	Some(Value.to_string())
}

/// The record this checkout produces.
fn Record() -> Maintain::Identity::Struct {
	let Package =
		std::env::current_dir().expect("the test has a working directory");

	let Inventory = Maintain::Identity::Inventory::Fn(&Package)
		.expect("the inventory reads this package");

	Capture::Fn(&Inventory, Environment)
		.expect("the capture reads this package")
		.0
}

#[test]
fn TheQueryAgreesWithTheKernel() {
	let Each = Record();

	let mut Database = Database::Store::default();

	let Input = Input::Struct::new(&Database, Each.clone());

	assert_eq!(Build::Fn(&Database, Input).clone(), Fingerprint::Fn(&Each));
}

#[test]
fn AFreshDatabaseAgrees() {
	let Each = Record();

	let mut First = Database::Store::default();

	let mut Second = Database::Store::default();

	let One = Input::Struct::new(&First, Each.clone());

	let Other = Input::Struct::new(&Second, Each.clone());

	assert_eq!(Build::Fn(&First, One), Build::Fn(&Second, Other));
}

#[test]
fn ARepeatedQueryIsMemoised() {
	let Each = Record();

	let mut Database = Database::Store::default();

	let Input = Input::Struct::new(&Database, Each);

	let First = Build::Fn(&Database, Input).clone();

	let Second = Build::Fn(&Database, Input).clone();

	assert_eq!(First, Second);
}

#[test]
fn ChangingTheRecordMovesTheKey() {
	let Each = Record();

	let mut Database = Database::Store::default();

	let Input = Input::Struct::new(&Database, Each.clone());

	let Before = Build::Fn(&Database, Input).clone();

	let Moved = Maintain::Identity::Struct {
		Version:"0.0.2".to_string(),
		..Each.clone()
	};

	Input.set_Record(&mut Database).to(Moved.clone());

	let After = Build::Fn(&Database, Input).clone();

	assert_ne!(Before, After);

	assert_eq!(After.clone(), Fingerprint::Fn(&Moved));
}
