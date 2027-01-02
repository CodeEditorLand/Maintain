//! # Provenance::Digest::Session::Digests::Directory_Digest: memoized directory digest

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session) fn Directory_Digest(&self, Full: &Path) -> Option<(String, u64)> {
		self.Inner.Directory_Digest(Full)
	}
}

use std::path::Path;
