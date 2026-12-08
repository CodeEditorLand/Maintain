//! # Identity::Snapshot::Digest: the revision digest
//!
//! ## What this is
//!
//! The seal over one source snapshot, under the domain
//! `Land.Identity.Revision.v1`.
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
//!
//! Implementation detail: `Domain` is used by `Fn` alone.

/// The domain string every revision digest is separated by.
const Domain:&str = "Land.Identity.Revision.v1";

/// The revision digest of one snapshot, as 64 hexadecimal characters.
pub fn Fn(Snapshot:&super::Struct) -> String {
	super::super::Seal::Fn(Domain, Snapshot)
}
