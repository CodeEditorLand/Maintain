//! # Provenance::Digest::Certificate::Resolve_Certificate_Row: digest resolver for certificate rows that are not canonical tree digests

/// The owning generator's digest resolver for certificate rows that are not
/// canonical tree digests: KnowledgeDCE's `Glob` rows are composite JSON
/// digests resolved from the KnowledgeDCE ingest map, and
/// `Target/Knowledge.redb#<Section>` rows resolve through `Section::Digest::Fn`
/// (store tables, contribution tables and derived sections); every other row
/// returns `None` so the canonical `Hosted::Digest::Tree` verifier handles it.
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

	let Digests = Certificate_Digests(Certificate, Root);

	let Root = Root.to_path_buf();

	move |Row, _| {
		Resolve_Certificate_Digest(Row, &Digests, &Root, Snapshot.as_ref())
	}
}

use crate::Provenance::Digest::Certificate::Certificate_Digests::Fn as Certificate_Digests;
use crate::Provenance::Digest::Certificate::Certificate_Uses_Derived::Fn as Certificate_Uses_Derived;
use crate::Provenance::Digest::Certificate::Resolve_Certificate_Digest::Fn as Resolve_Certificate_Digest;
use crate::Provenance::Digest::Section::Open_Derived_Snapshot::Fn as Open_Derived_Snapshot;
use std::path::Path;
