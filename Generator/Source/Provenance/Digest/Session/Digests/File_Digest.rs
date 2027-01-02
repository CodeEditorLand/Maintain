//! # Provenance::Digest::Session::Digests::File_Digest: memoized file digest

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session)  fn File_Digest(&self, Full: &Path) -> Option<(String, u64)> {
		let Key = Full.to_string_lossy().into_owned();

		if let Some(Found) = Lock(&self.Files).get(&Key) {
			return Found.clone();
		}

		let Value = match &self.Persistent {
			Some(Policy) => {
				Hosted::Derivation::Incremental::File_Digest_With(Policy, Full)
					.ok()
			},

			None => {
				match File(Full) {
					Ok((SHA, Bytes)) => Some((SHA, Bytes)),

					Err(_) => None,
				}
			},
		};

		Lock(&self.Files).insert(Key, Value.clone());

		Value
	}
}

use crate::Provenance::Digest::Session::Lock::Fn as Lock;
use crate::Provenance::Digest::Tree::File::Fn as File;
use std::path::Path;
