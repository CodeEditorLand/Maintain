//! # Provenance::Digest::Session::Digests::Section_Digest: memoized section digest

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session)  fn Section_Digest(
		&self,

		Selector: &str,
	) -> Option<Result<(String, u64), String>> {
		if let Some(Found) = Lock(&self.Sections).get(Selector) {
			return Found.clone();
		}

		let Value = Section_Digest(self.Root, Selector, self.Snapshot);

		Lock(&self.Sections).insert(Selector.to_string(), Value.clone());

		Value
	}
}

use crate::Provenance::Digest::Section::Digest::Fn as Section_Digest;
use crate::Provenance::Digest::Session::Lock::Fn as Lock;
