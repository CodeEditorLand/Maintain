//! # Maintain::Test::Knowledge::RoundTrip: a record survives close and reopen
//!
//! ## Contract
//!
//! - `Database::Type::Fn(<Root>)` / `Write` / drop / `Open` / `Read`: returns
//!   the exact written bytes for the metadata record.
//! - `Reader::Fn(<Root>, Scope::Enum::Map)`: returns metadata with `Derivation`
//!   equal to `"Test"`.
//! - Refuses `Reader::Fn(<Root>, Scope::Enum::Plan)` when the database has no
//!   metadata (mechanism: `Result` error).
//! - `Identity::Fn(<Profile>, <Record>)`: returns a 64-character digest.
//!
//! ## Limits
//!
//! - Uses one metadata record in a temporary file and removes it afterwards; it
//!   does not test concurrent access or other tables.
//!
//! Test harness: the two test functions share the temporary database path and
//! metadata fixture.
//!
//! Because: reopening the file proves durability beyond the writer's object;
//! the reader opens its own handle and needs the writer released.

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

use std::path::PathBuf;

use Maintain::{
	Identity::Profile,
	Knowledge::{Database, Identity, Reader, Record, Scope},
};
use Tabular::Table;

/// Write, close, reopen, read.
#[test]
fn RoundTrip() {
	let Root:PathBuf = std::env::temp_dir()
		.join(format!("Maintain-Knowledge-RoundTrip-{}", std::process::id()));

	let _ = std::fs::remove_file(&Root);

	let Store = Database::Type::Fn(&Root).expect("the database is created");

	let Each = Record::Metadata::Type {
		Derivation:"Test".to_string(),

		Projection:"Test".to_string(),

		Schema:"Land.Knowledge.Metadata/0".to_string(),

		Scope:Scope::Enum::Map.Text().to_string(),
	};

	let Bytes = serde_json::to_vec(&Each).expect("the record is serialisable");

	let Key = Identity::Fn(Profile::Enum::Declared, &Each).Text().to_string();

	assert_eq!(Key.len(), 64, "a logical identity is a full SHA-256 digest");

	Store
		.Write(Table::Metadata, Table::MetadataKey, &Bytes)
		.expect("the record is written");

	drop(Store);

	let Store = Database::Type::Open(&Root).expect("the database reopens");

	let Read = Store
		.Read(Table::Metadata, Table::MetadataKey)
		.expect("the record is read")
		.expect("the record is present");

	assert_eq!(Read, Bytes);

	// The reader opens its own handle; the writer must be released first or the
	// read-only open cannot acquire the file lock.
	drop(Store);

	let Opened =
		Reader::Fn(&Root, Scope::Enum::Map).expect("the database is a Map");

	assert_eq!(Opened.Metadata().Derivation, "Test");

	let _ = std::fs::remove_file(&Root);
}

/// A database that cannot state its schema or scope is not a Plan.
#[test]
fn reader_refuses_a_database_without_metadata() {
	let Root:PathBuf = std::env::temp_dir()
		.join(format!("Maintain-Knowledge-Reader-{}", std::process::id()));

	let _ = std::fs::remove_file(&Root);

	let _ = Database::Type::Fn(&Root).expect("the database is created");

	match Reader::Fn(&Root, Scope::Enum::Plan) {
		Ok(_) => panic!("a database without metadata is not a Plan"),

		Err(_) => {},
	}

	let _ = std::fs::remove_file(&Root);
}
