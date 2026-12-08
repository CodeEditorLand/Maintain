//! # Identity::Snapshot::Digest: the revision digest
//!
//! ## What this is
//!
//! The seal over one source snapshot, under the `Revision` question, the
//! record's schema and one profile.
//!
//! ## Why it exists
//!
//! The revision digest is the answer to "which source", and it is the only
//! domain digest a reader can check without the build: two builds that name
//! different revisions came from different sources, whatever else they share.
//! Sealing the snapshot value rather than a formatted string is what lets a
//! second language recompute it from the same fields.
//!
//! ## What it refuses
//!
//! - A commit alone: a dirty tree has no commit that names it, so the snapshot
//!   carries the bytes of every path that differs.
//! - A branch name alone: a branch is a moving pointer, and two builds on one
//!   branch are not the same source.
//! - A second domain: this digest is never taken under the build key's domain,
//!   so a revision can never be mistaken for a build.
//! - A namespace of its own: the name comes from `Domain::Name`, so a schema-2
//!   digest names its profile and cannot be read as a v1 digest.
//!
//! Implementation detail: `Name` is used by `Fn` alone.

use super::super::{Digest, Domain, Profile, Schema, Seal};

/// The revision digest of one snapshot.
pub fn Fn(
	Schema:Schema::Type,

	Profile:Profile::Enum,

	Snapshot:&super::Struct,
) -> Digest::Type {
	let Name =
		Domain::Name::Fn(Domain::Question::Enum::Revision, &Schema, Profile);

	Seal::Fn(Profile, &Name, Snapshot)
}
