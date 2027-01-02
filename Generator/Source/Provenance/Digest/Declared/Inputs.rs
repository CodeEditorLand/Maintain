//! # Provenance::Digest::Declared::Inputs: classify and digest every declared input in declaration order

/// Classify and digest every declared input in declaration order.
pub fn Fn(
	Root: &Path,

	Declared: &[&str],
) -> Vec<ModelDigest_RowRow> {
	Declared.iter().map(|Each| Input(Root, *Each)).collect()
}

use crate::Provenance::Digest::Declared::Input::Fn as Input;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
use std::path::Path;
