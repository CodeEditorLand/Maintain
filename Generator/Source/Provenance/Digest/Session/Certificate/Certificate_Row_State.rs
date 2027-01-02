//! # Provenance::Digest::Session::Certificate::Certificate_Row_State: current state, digest and bytes of one certificate row

impl<'a> super::super::Struct<'a> {
	/// The canonical state, digest and byte count of one certificate row under
	/// the Maintain provenance certificate-error digest convention.
	pub(in crate::Provenance::Digest::Session) fn Certificate_Row_State(
		&self,

		Certificate: &Hosted::Derivation::Certificate,

		Row: &Hosted::Certificate::DigestRow,
	) -> (&'static str, String, u64) {
		self.Inner.Certificate_Row_State(
			Certificate,
			Row,
			Hosted::Certificate::Row_State::Error_Digest::Certificate_Error,
		)
	}
}
