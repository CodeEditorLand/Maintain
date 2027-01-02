//! # Provenance::Digest::Declared::Output: classify and digest one declared output

/// Classify and digest one declared output.
pub fn Fn(
	Root: &Path,

	Declared: &str,
) -> ModelDigest_RowRow {
	Output_With(Root, Declared, None)
}

use crate::Provenance::Digest::Declared::Output_With::Fn as Output_With;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
use std::path::Path;
