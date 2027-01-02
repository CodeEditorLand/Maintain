//! # Provenance::Digest::Certificate::Certificate_Digests: KnowledgeDCE composite glob digests for one certificate

pub(super) fn Fn(
	Certificate: &Hosted::Derivation::Certificate,

	Root: &Path,
) -> Option<BBTreeMap<String, String>> {
	match Certificate.Domain == crate::KnowledgeDCE::Contract::Domain_ID
		&& Certificate.Inputs.iter().any(|Row| Row.Kind == "Glob")
	{
		true => crate::KnowledgeDCE::Digest::Digests_Only(Root).ok(),

		false => None,
	}
}

use bbtree::unsync::BBTreeMap;
use std::path::Path;
