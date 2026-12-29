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
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
