//! # Test::Knowledge::RoundTrip::Cases::RoundTrip: Write, close, reopen, read.

/// Write, close, reopen, read.
#[test]
fn RoundTrip() {
	let Root: PathBuf = TestSupport::Scratch::File::Fn(
		"Maintain-Knowledge-RoundTrip",
		"store",
		"redb",
	);

	let Store = Database::KnowledgeDatabase::Fn(&Root)
		.expect("the database is created");

	let Each = Record::Metadata::RecordMetadata {
		Derivation: "Test".to_string(),

		Projection: "Test".to_string(),

		Schema: "Land.Knowledge.Metadata/0".to_string(),

		Scope: Scope::KnowledgeScopeEnum::Map.Text().to_string(),
	};

	let Bytes = serde_json::to_vec(&Each).expect("the record is serialisable");

	assert_eq!(
		::Knowledge::Identity::Fn::Fn(
			Profile::IdentityProfile::Declared,
			&Each
		)
		.Text()
		.to_string()
		.len(),
		64,
		"a logical identity is a full SHA-256 digest"
	);

	Store
		.Write(
			Table::Foundation::Identity::Metadata::Const,
			Table::Foundation::Identity::MetadataKey::Const,
			&Bytes,
		)
		.expect("the record is written");

	drop(Store);

	let Store =
		Database::KnowledgeDatabase::Open(&Root).expect("the database reopens");

	assert_eq!(
		Store
			.Read(
				Table::Foundation::Identity::Metadata::Const,
				Table::Foundation::Identity::MetadataKey::Const
			)
			.expect("the record is read")
			.expect("the record is present"),
		Bytes
	);

	// The reader opens its own handle; the writer must be released first or the
	// read-only open cannot acquire the file lock.
	drop(Store);

	assert_eq!(
		Reader::Fn::Fn(&Root, Scope::KnowledgeScopeEnum::Map)
			.expect("the database is a Map")
			.Metadata()
			.Derivation,
		"Test"
	);

	let _ = std::fs::remove_file(&Root);
}

use std::path::PathBuf;

use Identity::Profile;
use ::Knowledge::{Database, Reader, Record, Scope};
use Tabular::Storage::Table;
