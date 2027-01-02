//! # Provenance::Digest::Session::Digests::File_Digest: memoized file digest

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session) fn File_Digest(&self, Full: &Path) -> Option<(String, u64)> {
		self.Inner.File_Digest(Full)
	}
}

use std::path::Path;
