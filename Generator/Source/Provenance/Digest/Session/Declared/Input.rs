//! # Provenance::Digest::Session::Declared::Input: classify and digest one declared input, memoized for this session

impl<'a> super::super::Struct<'a> {
	/// Classify and digest one declared input, memoized for this session.
	pub fn Input(
		&self,

		Declared: &str,
	) -> ModelDigest_RowRow {
		let Path = Clean(Declared).to_string();

		if let Some(Found) = Lock(&self.Inputs).get(&Path) {
			return Found.clone();
		}

		let Row = self.Compute_Input(&Path);

		Lock(&self.Inputs).insert(Path, Row.clone());

		Row
	}
}

use crate::Provenance::Digest::Declared::Clean::Fn as Clean;
use crate::Provenance::Digest::Session::Lock::Fn as Lock;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
use std::path::Path;
