//! # Provenance::Digest::Session::Certificate::Certificate_Section_Root: Merkle root over the current state of one certificate input or output section

impl<'a> super::super::Struct<'a> {
	/// Merkle root over the current state of one certificate input or output
	/// section: each leaf records the certificate row identity plus the
	/// session's current digest (or its deterministic missing/unreadable
	/// state), so an unchanged section keeps its exact root and a changed
	/// byte, path, kind, policy or read state changes it.
	pub fn Certificate_Section_Root(
		&self,

		Certificate: &Hosted::Derivation::Certificate,

		Rows: &[Hosted::Certificate::DigestRow],
	) -> String {
		let Current: Vec<ModelDigest_RowRow> = Rows
			.iter()
			.map(|Row| {
				let (State, SHA, Bytes) =
					self.Certificate_Row_State(Certificate, Row);

				ModelDigest_RowRow {
					Path: Row.Path.clone(),

					Kind: format!("{}\u{1f}{State}", Row.Kind),

					SHA256: SHA,

					Bytes,

					Policy: Row.Policy.clone(),
				}
			})
			.collect();

		Merkle_Root(&Current)
	}
}

use crate::Provenance::Merkle::Root as Merkle_Root;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
use std::path::Path;
