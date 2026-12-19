//! # Knowledge::RoundTrip: a record survives close and reopen
//!
//! ## What this is
//!
//! One metadata record written through the storage boundary, the handle
//! dropped, the file reopened, and the record read back byte for byte under
//! the identity it was written with.
//!
//! ## Why it exists
//!
//! The storage boundary is only a boundary if the commit is durable: a write
//! that returns before the transaction commits, or a read that depends on the
//! writer's open handle, would pass an in-process test and lose the record on
//! the next process. Reopening is what makes the test about the file rather
//! than about the object.
//!
//! ## What it refuses
//!
//! - An in-memory store: the path is a real file, and the handle is dropped.
//! - A comparison by shape: the bytes are compared, not the fields.
//! - A silent absence: a missing record fails the test instead of yielding an
//!   empty value.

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
use Store::Table;

/// Write, close, reopen, read.
#[test]
fn RoundTrip() {
	let Root:PathBuf = std::env::temp_dir()
		.join(format!("Maintain-Knowledge-RoundTrip-{}", std::process::id()));

	let _ = std::fs::remove_file(&Root);

	let Store = Database::Type::Fn(&Root).expect("the database is created");

	let Each = Record::Metadata::Type {
		Schema:"Land.Knowledge.Metadata/0".to_string(),

		Scope:Scope::Enum::Map.Text().to_string(),

		Derivation:"Test".to_string(),

		Projection:"Test".to_string(),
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
