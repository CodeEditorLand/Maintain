//! # Provenance::Digest::Session::Digests::Directory_Digest: memoized directory digest

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session)  fn Directory_Digest(&self, Full: &Path) -> Option<(String, u64)> {
		let Key = Full.to_string_lossy().into_owned();

		if let Some(Found) = Lock(&self.Directories).get(&Key) {
			return Found.clone();
		}

		let Value = match Directory(Full) {
			Ok((SHA, Bytes)) => Some((SHA, Bytes)),

			Err(_) => None,
		};

		Lock(&self.Directories).insert(Key, Value.clone());

		Value
	}
}

use crate::Provenance::Digest::Session::Lock::Fn as Lock;
use crate::Provenance::Digest::Tree::Directory::Fn as Directory;
use std::path::Path;
