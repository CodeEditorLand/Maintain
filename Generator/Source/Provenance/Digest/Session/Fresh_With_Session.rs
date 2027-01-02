//! # Provenance::Digest::Session::Fresh_With_Session: freshness verification over this session

impl<'a> super::Struct<'a> {
	/// Freshness verification of one certificate over this session's memoized
	/// rows, rooted at `Root`.
	pub fn Fresh_With_Session(
		&self,

		Certificate: &Hosted::Derivation::Certificate,

		Root: &Path,
	) -> Vec<Hosted::Certificate::Problem> {
		Hosted::Certificate::Fresh::With_Session(Certificate, Root, &self.Inner)
	}
}

use std::path::Path;
