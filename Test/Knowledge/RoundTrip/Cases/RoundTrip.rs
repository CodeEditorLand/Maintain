//! # Test::Knowledge::RoundTrip::Cases::RoundTrip: Write, close, reopen, read.

/// Write, close, reopen, read.
#[test]
fn Fn() {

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

	assert_eq!(
		LibraryMaintain::Knowledge::Identity::Fn::Fn(
			Profile::Enum::Declared,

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

	let Store = Database::Type::Open(&Root).expect("the database reopens");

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
		Reader::Fn::Fn(&Root, Scope::Enum::Map)
			.expect("the database is a Map")
			.Metadata()
			.Derivation,

		"Test"
	);

	let _ = std::fs::remove_file(&Root);
}

use std::path::PathBuf;

use Identity::Profile;

use LibraryMaintain::Knowledge::{Database, Reader, Record, Scope};

use Tabular::Storage::Table;
