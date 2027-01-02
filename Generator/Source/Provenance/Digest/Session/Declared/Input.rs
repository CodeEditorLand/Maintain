//! # Provenance::Digest::Session::Declared::Input: classify and digest one declared input, memoized for this session

impl<'a> super::super::Struct<'a> {
	/// Classify and digest one declared input, memoized for this session.
	pub fn Input(
		&self,

		Declared: &str,
	) -> ModelDigest_RowRow {
		self.Inner.Declared_Input(&Vocabulary::Struct, Declared)
	}
}

use crate::Provenance::Digest::Declared::Vocabulary;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
