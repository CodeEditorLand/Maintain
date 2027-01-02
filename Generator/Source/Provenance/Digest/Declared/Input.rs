//! # Provenance::Digest::Declared::Input: classify and digest one declared input

/// Classify and digest one declared input.
pub fn Fn(
	Root: &Path,

	Declared: &str,
) -> ModelDigest_RowRow {
	Input_With(Root, Declared, None)
}

use crate::Provenance::Digest::Declared::Input_With::Fn as Input_With;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
use std::path::Path;
