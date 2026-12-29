//! # Test::Knowledge::RoundTrip::Cases::reader_refuses_a_database_without_metadata: A database that cannot state its schema or scope is not a Plan.

/// A database that cannot state its schema or scope is not a Plan.
#[test]
fn Fn() {
	let Root:PathBuf = std::env::temp_dir()
		.join(format!("Maintain-Knowledge-Reader-{}", std::process::id()));

	let _ = std::fs::remove_file(&Root);

	let _ = Database::Type::Fn(&Root).expect("the database is created");

	match Reader::Fn::Fn(&Root, Scope::Enum::Plan) {
		Ok(_) => panic!("a database without metadata is not a Plan"),

		Err(_) => {},
	}

	let _ = std::fs::remove_file(&Root);
}

use std::path::PathBuf;

use Identity::Profile;
use LibraryMaintain::Knowledge::{Reader};
use ::Knowledge::{Database, Record, Scope};
use Tabular::Storage::Table;
