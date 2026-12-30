//! # Test::Knowledge::Reconcile::Support::Bytes: One record's canonical bytes.

/// One record's canonical bytes.
pub(crate) fn Fn(Identity:&str) -> Vec<u8> {
	serde_json::to_vec(&serde_json::json!({
		"Identity": Identity,
		"Schema": "Land.Protocol.Operation/0",
	}))
	.expect("the record is serialisable")
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use ::Knowledge::{Database, Export, Reader, Record, Scope};
use LibraryMaintain::Knowledge::Reconcile;
use Tabular::Storage::Table;
