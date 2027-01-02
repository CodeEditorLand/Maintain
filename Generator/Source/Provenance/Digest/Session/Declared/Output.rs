//! # Provenance::Digest::Session::Declared::Output: classify and digest one declared output, memoized for this session

impl<'a> super::super::Struct<'a> {
	/// Classify and digest one declared output, memoized for this session.
	pub fn Output(
		&self,

		Declared: &str,
	) -> ModelDigest_RowRow {
		if let Some(Found) = Lock(&self.Outputs).get(Declared) {
			return Found.clone();
		}

		let Row = self.Compute_Output(Declared);

		Lock(&self.Outputs).insert(Declared.to_string(), Row.clone());

		Row
	}
}

use crate::Provenance::Digest::Session::Lock::Fn as Lock;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
