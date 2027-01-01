//! # Test::Knowledge::RoundTrip::Cases::reader_refuses_a_database_without_metadata: A database that cannot state its schema or scope is not a Plan.

/// A database that cannot state its schema or scope is not a Plan.
#[test]
fn Reader_Refuses_A_Database_Without_Metadata() {

	let Root:PathBuf = TestSupport::Scratch::File::Fn(
		"Maintain-Knowledge-Reader",

		"store",

		"redb",
	);

	let _ = Database::KnowledgeDatabase::Fn(&Root).expect("the database is created");

	match Reader::Fn::Fn(&Root, Scope::KnowledgeScopeEnum::Plan) {
		Ok(_) => panic!("a database without metadata is not a Plan"),

		Err(_) => {},
	}

	let _ = std::fs::remove_file(&Root);
}

use std::path::PathBuf;

use ::Knowledge::{
	Database,
	Reader,
	Scope,
};
