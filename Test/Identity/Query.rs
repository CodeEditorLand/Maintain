//! # Maintain::Test::Identity::Query: memoised query agrees with the pure kernel
//!
//! ## Contract
//!
//! - `Build::Fn(<Database>, <Input>)`: equals `Fingerprint::Fn(<Record>)` for
//!   the same record on a fresh store.
//! - `MUST` return the same key from two fresh databases, return the same key
//!   on a repeated query, and move the key when the record is changed.
//! - `MUST` equal the pure kernel after the record changes.
//!
//! ## Limits
//!
//! - Runs on the current checkout's captured record, not a pinned commit.
//! - Does not test cache invalidation beyond setting a new record, or query
//!   persistence across processes.
//!
//! Test harness: the four test functions share the `Environment` and `Record`
//! fixtures.
//!
//! Because: Salsa is only safe if it changes when the derivation runs and
//! never what it produces; a memoised answer must equal the direct kernel.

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

/// Assert a query over a fresh database equals the pure fingerprint.
#[test]
fn TheQueryAgreesWithTheKernel() {
	let Each = Record();

	let mut Database = Database::Store::default();

	let Input = Input::Struct::new(&Database, Each.clone());

	assert_eq!(Build::Fn(&Database, Input).clone(), Fingerprint::Fn(&Each));
}

/// Assert two fresh databases return the same key for the same record.
#[test]
fn AFreshDatabaseAgrees() {
	let Each = Record();

	let mut First = Database::Store::default();

	let mut Second = Database::Store::default();

	let One = Input::Struct::new(&First, Each.clone());

	let Other = Input::Struct::new(&Second, Each.clone());

	assert_eq!(Build::Fn(&First, One), Build::Fn(&Second, Other));
}

/// Assert a repeated query on one database returns the same key.
#[test]
fn ARepeatedQueryIsMemoised() {
	let Each = Record();

	let mut Database = Database::Store::default();

	let Input = Input::Struct::new(&Database, Each);

	let First = Build::Fn(&Database, Input).clone();

	let Second = Build::Fn(&Database, Input).clone();

	assert_eq!(First, Second);
}

/// Assert changing the record moves the key and still equals the pure
/// fingerprint.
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
