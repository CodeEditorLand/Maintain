//! # Provenance::Digest::Certificate::Fresh_Certificate_With: freshness verification with one caller-owned derived read snapshot

/// Freshness verification with one caller-owned derived read snapshot shared
/// by every certificate row resolved in the operation.
pub fn Fn(
	Certificate: &Hosted::Derivation::Certificate,

	Root: &Path,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> Vec<Hosted::Certificate::Problem> {
	Hosted::Certificate::Fresh_With(
		Certificate,
		Root,
		Resolve_Certificate_Row_With(Certificate, Root, Snapshot),
	)
}

use crate::Provenance::Digest::Certificate::Resolve_Certificate_Row_With::Fn as Resolve_Certificate_Row_With;
use std::path::Path;
