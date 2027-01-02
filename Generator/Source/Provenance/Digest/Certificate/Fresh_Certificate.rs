//! # Provenance::Digest::Certificate::Fresh_Certificate: freshness verification for one certificate

/// Freshness verification for one certificate with the owning generator's
/// digest convention applied to rows that are not canonical tree digests.
///
/// KnowledgeDCE's two `Glob` rows are composite JSON digests over selected
/// fact tables and profile files, not the canonical tree row stream; they are
/// resolved from the KnowledgeDCE ingest map so existing certificate bytes
/// and keys stay unchanged. Every other row and domain uses
/// `Hosted::Certificate::Fresh::Fn` directly.
pub fn Fn(
	Certificate: &Hosted::Derivation::Certificate,

	Root: &Path,
) -> Vec<Hosted::Certificate::Problem> {
	let Snapshot = match Certificate_Uses_Derived(Certificate) {
		true => Open_Derived_Snapshot(Root),

		false => None,
	};

	Fresh_Certificate_With(Certificate, Root, Snapshot.as_ref())
}

use crate::Provenance::Digest::Certificate::Certificate_Uses_Derived::Fn as Certificate_Uses_Derived;
use crate::Provenance::Digest::Certificate::Fresh_Certificate_With::Fn as Fresh_Certificate_With;
use crate::Provenance::Digest::Section::Open_Derived_Snapshot::Fn as Open_Derived_Snapshot;
use std::path::Path;
