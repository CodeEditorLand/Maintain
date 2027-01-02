//! # Provenance::Digest::Session::Digests::Section_Digest: memoized section digest

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session) fn Section_Digest(
		&self,

		Selector: &str,
	) -> Option<Result<(String, u64), String>> {
		self.Inner.Section_Digest(Selector)
	}
}
