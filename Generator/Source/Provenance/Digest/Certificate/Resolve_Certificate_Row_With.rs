//! # Provenance::Digest::Certificate::Resolve_Certificate_Row_With: digest resolver over a caller-owned derived read snapshot

/// The owning generator's digest resolver over a caller-owned derived read
/// snapshot shared by every row resolved in the operation.
pub fn Fn<'a>(
	Certificate: &Hosted::Derivation::Certificate,

	Root: &'a Path,

	Snapshot: Option<&'a Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> impl Fn(
	&Hosted::Certificate::DigestRow,

	&Path,
) -> Option<Result<(String, u64), String>>
+ Sync
+ 'a {
	let Digests = Certificate_Digests(Certificate, Root);

	move |Row, _| Resolve_Certificate_Digest(Row, &Digests, Root, Snapshot)
}

use crate::Provenance::Digest::Certificate::Certificate_Digests::Fn as Certificate_Digests;
use crate::Provenance::Digest::Certificate::Resolve_Certificate_Digest::Fn as Resolve_Certificate_Digest;
use std::path::Path;
