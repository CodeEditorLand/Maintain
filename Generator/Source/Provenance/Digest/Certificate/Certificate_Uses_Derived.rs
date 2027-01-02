//! # Provenance::Digest::Certificate::Certificate_Uses_Derived: whether a certificate names a derived section path

pub(super) fn Fn(
	Certificate: &Hosted::Derivation::Certificate,
) -> bool {
	Certificate
		.Inputs
		.iter()
		.chain(Certificate.Outputs.iter())
		.any(|Row| Derived_Section_Path(&Row.Path))
}

use crate::Provenance::Digest::Section::Derived_Path::Fn as Derived_Section_Path;
