//! # Derivation::Catalog::Test::File_Artifact_Marker_Output: expected marker output row for the file artifact
//!
//! ## Contract
//!
//! - `Fn(At: &Path) -> Hosted::Stage::Cache::Output`: the expected `file-artifact.txt` output row with its file digest.
//!
//! ## Limits
//!
//! - Test-only helper.

pub(super) fn Fn(At: &Path) -> Hosted::Stage::Cache::Output {
	Hosted::Stage::Cache::Output {
		At: String::from("file-artifact.txt"),

		Digest: Hosted::Digest::File::Fn(At).expect("artifact digest"),
	}
}

use std::path::Path;
