//! # Provenance::Digest::Session::Certificate::Certificate_Section_Root: Merkle root over the current state of one certificate input or output section

impl<'a> super::super::Struct<'a> {
	/// Merkle root over the current state of one certificate input or output
	/// section: canonical `<Kind>\u{1f}<State>` rows from
	/// `Hosted::Certificate::Session::{Section_Rows}` under the Maintain
	/// certificate-error digest convention, folded through the Maintain
	/// `Merkle::Root` owner so an unchanged section keeps its exact root.
	pub fn Certificate_Section_Root(
		&self,

		Certificate: &Hosted::Derivation::Certificate,

		Rows: &[Hosted::Certificate::DigestRow],
	) -> String {
		let Current = self.Inner.Section_Rows(
			Certificate,
			Rows,
			Hosted::Certificate::Row_State::Error_Digest::Certificate_Error,
		);

		Merkle_Root(&Current)
	}
}

use crate::Provenance::Merkle::Root as Merkle_Root;
