//! # Provenance::Digest::Certificate::Resolve_Certificate_Row: resolver view for non-canonical certificate rows

/// The owning generator's digest resolver for certificate rows that are not
/// canonical tree digests, over one derived snapshot opened for this
/// certificate: KnowledgeDCE's `Glob` rows are composite JSON digests resolved
/// from the KnowledgeDCE ingest map, and `Target/Knowledge.redb#<Section>` rows
/// resolve through `Derived_Resolver::Owned` (section codec and store tables);
/// every other row returns `None` so the canonical `Hosted::Digest::Tree`
/// verifier handles it.
///
/// Shared by `Certificate::Fresh_Certificate::Fn`,
/// `Hosted::Derivation::Drift::Declaration::Verify_With::Fn` and
/// `Hosted::Derivation::Drift::Certificate::Verify_Certificate_With::Fn` so
/// gates and the provenance manifest use one resolver.
pub fn Fn(
	Certificate: &Hosted::Derivation::Certificate,

	Root: &Path,
) -> impl Fn(
	&Hosted::Certificate::DigestRow,

	&Path,
) -> Option<Result<(String, u64), String>>
+ Sync
+ 'static {
	let Snapshot = match Certificate_Uses_Derived(Certificate) {
		true => Open_Derived_Snapshot(Root),

		false => None,
	};

	let Resolver = Derived_Resolver::Owned::For_Certificate(
		Certificate,
		Root,
		Snapshot,
	);

	move |Row, At| Resolver.Resolve(Row, At)
}

use crate::Provenance::Digest::Certificate::Certificate_Uses_Derived::Fn as Certificate_Uses_Derived;
use crate::Provenance::Digest::Certificate::Derived_Resolver as Derived_Resolver;
use crate::Provenance::Digest::Section::Open_Derived_Snapshot::Fn as Open_Derived_Snapshot;
use std::path::Path;
