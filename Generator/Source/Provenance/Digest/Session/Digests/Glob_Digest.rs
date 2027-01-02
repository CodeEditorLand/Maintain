//! # Provenance::Digest::Session::Digests::Glob_Digest: memoized glob digest

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session) fn Glob_Digest(&self, Pattern: &str) -> Option<(String, u64)> {
		self.Inner.Glob_Digest(Pattern)
	}
}
