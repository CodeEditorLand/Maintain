//! # Provenance::Digest::Certificate::Resolve_Certificate_Row_With: resolver view over a caller-owned derived read snapshot

/// The owning generator's digest resolver over a caller-owned derived read
/// snapshot shared by every row resolved in the operation, through
/// `Derived_Resolver::Struct::Resolve_Certificate` for this certificate's
/// composite-glob ownership.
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
	let Resolver = Derived_Resolver::Struct::New(Root, Snapshot);

	let DCE = Derived_Resolver::Struct::Uses_Knowledge_DCE(Certificate);

	move |Row, At| Resolver.Resolve_Certificate(DCE, Row, At)
}

use crate::Provenance::Digest::Certificate::Derived_Resolver as Derived_Resolver;
use std::path::Path;
