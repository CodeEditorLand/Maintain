//! # Provenance::Digest::Session::Certificate::Certificate_Uses_Knowledge_DCE: whether a certificate uses KnowledgeDCE composite globs

impl<'a> super::super::Struct<'a> {
	pub(in crate::Provenance::Digest::Session)  fn Certificate_Uses_Knowledge_DCE(
		Certificate: &Hosted::Derivation::Certificate,
	) -> bool {
		Certificate.Domain == crate::KnowledgeDCE::Contract::Domain_ID
			&& Certificate.Inputs.iter().any(|Row| Row.Kind == "Glob")
	}
}
