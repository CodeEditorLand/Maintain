//! # Test::Knowledge::Reconcile::Support::Bytes: One record's canonical bytes.

use std::path::{Path, PathBuf};

use LibraryMaintain::{
	Identity::{Digest, Profile},
	Knowledge::{Database, Export, Reader, Reconcile, Record, Scope},
};
use Tabular::Table;

/// One record's canonical bytes.
pub(crate) fn Fn(Identity:&str) -> Vec<u8> {
	serde_json::to_vec(&serde_json::json!({
		"Identity": Identity,
		"Schema": "Land.Protocol.Operation/0",
	}))
	.expect("the record is serialisable")
}
