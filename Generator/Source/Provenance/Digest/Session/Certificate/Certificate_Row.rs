//! # Provenance::Digest::Session::Certificate::Certificate_Row: memoized digest resolver for one certificate row

impl<'a> super::super::Struct<'a> {
	/// The owning generator's digest resolver for one certificate row,
	/// memoized for this session through `Hosted::Certificate::Session`.
	/// `None` falls through to `Hosted::Certificate`'s canonical verifier so
	/// missing, empty-glob and unreadable findings keep their exact codes and
	/// messages.
	pub fn Certificate_Row(
		&self,

		Certificate: &Hosted::Derivation::Certificate,

		Row: &Hosted::Certificate::DigestRow,
	) -> Option<Result<(String, u64), String>> {
		self.Inner.Certificate_Row(Certificate, Row)
	}
}
