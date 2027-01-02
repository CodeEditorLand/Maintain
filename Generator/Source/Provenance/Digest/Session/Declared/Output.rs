//! # Provenance::Digest::Session::Declared::Output: classify and digest one declared output, memoized for this session

impl<'a> super::super::Struct<'a> {
	/// Classify and digest one declared output, memoized for this session.
	pub fn Output(
		&self,

		Declared: &str,
	) -> ModelDigest_RowRow {
		self.Inner.Declared_Output(&Vocabulary::Struct, Declared)
	}
}

use crate::Provenance::Digest::Declared::Vocabulary;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
