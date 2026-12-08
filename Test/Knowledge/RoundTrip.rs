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

use std::path::PathBuf;

use Maintain::Identity::Profile;
use Maintain::Knowledge::{Database, Identity, Record, Scope, Table};

/// Write, close, reopen, read.
#[test]
fn RoundTrip() {
	let Root:PathBuf = std::env::temp_dir().join("Maintain-Knowledge-RoundTrip.redb");

	let _ = std::fs::remove_file(&Root);

	let Store = Database::Type::Fn(&Root).expect("the database is created");

	let Each = Record::Metadata::Type {
		Schema:"Land.Knowledge.Metadata/0".to_string(),
		Scope:Scope::Enum::Map.Text().to_string(),
		Derivation:"Test".to_string(),
		Projection:"Test".to_string(),
	};

	let Bytes = serde_json::to_vec(&Each).expect("the record is serialisable");

	let Key = Identity::Fn(Profile::Enum::Declared, &Each)
		.Text()
		.to_string();

	Store
		.Write(Table::Metadata, &Key, &Bytes)
		.expect("the record is written");

	drop(Store);

	let Store = Database::Type::Open(&Root).expect("the database reopens");

	let Read = Store
		.Read(Table::Metadata, &Key)
		.expect("the record is read")
		.expect("the record is present");

	assert_eq!(Read, Bytes);

	let _ = std::fs::remove_file(&Root);
}
