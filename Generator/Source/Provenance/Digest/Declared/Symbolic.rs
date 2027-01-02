//! # Provenance::Digest::Declared::Symbolic: symbolic declared-row shape

pub(in crate::Provenance::Digest) fn Fn(Path: &str) -> ModelDigest_RowRow {
	ModelDigest_RowRow {
		Path: Path.to_string(),

		Kind: String::from("Symbolic"),

		SHA256: String::new(),

		Bytes: 0,

		Policy: String::new(),
	}
}

use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
use std::path::Path;
