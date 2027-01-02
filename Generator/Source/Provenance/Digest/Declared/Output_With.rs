//! # Provenance::Digest::Declared::Output_With: classify and digest one declared output over one derived snapshot

/// Classify and digest one declared output, reading derived sections from one
/// caller-owned snapshot when present, through the generic
/// `Hosted::Certificate::Declared::Output` owner with the Maintain ledger
/// vocabulary and `Derived_Resolver`.
pub fn Fn(
	Root: &Path,

	Declared: &str,

	Snapshot: Option<&Store::Derived::Read::Snapshot::ReadSnapshotType>,
) -> ModelDigest_RowRow {
	let Resolver = Derived_Resolver::Struct::New(Root, Snapshot);

	let Source = Hosted::Certificate::Declared::Resolver_Source::New(&Resolver);

	Hosted::Certificate::Declared::Output(Root, &Source, &Vocabulary::Struct, Declared)
}

use crate::Provenance::Digest::Certificate::Derived_Resolver;
use crate::Provenance::Digest::Declared::Vocabulary;
use crate::Provenance::Model::Digest_Row::ModelDigest_RowRow as ModelDigest_RowRow;
use std::path::Path;
