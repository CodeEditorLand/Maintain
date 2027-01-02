//! # Provenance::Digest::Certificate::Fresh_Certificate_With: freshness verification with one caller-owned derived read snapshot

/// Freshness verification with one caller-owned derived read snapshot shared
/// by every certificate row resolved in the operation, through
/// `Hosted::Certificate::Fresh::With_Resolver` and `Derived_Resolver`.
pub fn Fn(
	Certificate: &Hosted::Derivation::Certificate,

	Root: &Path,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> Vec<Hosted::Certificate::Problem> {
	let Resolver = Derived_Resolver::Struct::New(Root, Snapshot);

	Hosted::Certificate::Fresh::With_Resolver(Certificate, Root, &Resolver)
}

use crate::Provenance::Digest::Certificate::Derived_Resolver as Derived_Resolver;
use std::path::Path;
