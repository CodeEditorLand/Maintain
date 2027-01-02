//! # Provenance::Digest::Session::Digests::Glob_Digest: memoized glob digest

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session)  fn Glob_Digest(&self, Pattern: &str) -> Option<(String, u64)> {
		if let Some(Found) = Lock(&self.Globs).get(Pattern) {
			return Found.clone();
		}

		let Value = match Glob(self.Root, Pattern) {
			Ok((SHA, Bytes)) => Some((SHA, Bytes)),

			Err(_) => None,
		};

		Lock(&self.Globs).insert(Pattern.to_string(), Value.clone());

		Value
	}
}

use crate::Provenance::Digest::Session::Lock::Fn as Lock;
use crate::Provenance::Digest::Tree::Glob::Fn as Glob;
