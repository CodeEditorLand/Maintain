//! # Provenance::Digest::Session::Certificate::Certificate_Row: memoized digest resolver for one certificate row

impl<'a> super::super::Struct<'a> {
	/// The owning generator's digest resolver for one certificate row,
	/// memoized for this session. `None` falls through to
	/// `Hosted::Certificate`'s canonical verifier so missing, empty-glob and
	/// unreadable findings keep their exact codes and messages.
	pub fn Certificate_Row(
		&self,

		Certificate: &Hosted::Derivation::Certificate,

		Row: &Hosted::Certificate::DigestRow,
	) -> Option<Result<(String, u64), String>> {
		let DCE = Self::Certificate_Uses_Knowledge_DCE(Certificate);

		let Key = format!(
			"{}\u{1f}{}\u{1f}{}",
			if DCE { "dce" } else { "canonical" },
			Row.Kind,
			Row.Path
		);

		if let Some(Found) = Lock(&self.Certificate_Rows).get(&Key) {
			return Found.clone();
		}

		let Value = self.Compute_Certificate_Row(DCE, Row);

		Lock(&self.Certificate_Rows).insert(Key, Value.clone());

		Value
	}
}

use crate::Provenance::Digest::Session::Lock::Fn as Lock;
