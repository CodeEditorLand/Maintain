//! # Identity::Fingerprint::Under: the build key under a stated profile
//!
//! ## What this is
//!
//! The seal over the whole record under one profile the caller names, with the
//! domain namespace derived from the record's own schema and that profile.
//!
//! ## Why it exists
//!
//! A schema-2 record may be sealed under either published profile, and the two
//! answers must be distinguishable after the fact. The namespace
//! `Land.Identity.Build.v<Schema>.<Profile>` is what makes them so: a Sorted
//! key and a Declared key over one record are different questions, and neither
//! can be read as the other.
//!
//! ## What it refuses
//!
//! - A profile without a schema: the record states its schema, and the
//!   namespace names both, so the key is a function of the record and not of a
//!   caller's guess.
//! - A domain of its own: the namespace is `Domain::Name::Fn`, so this file
//!   cannot spell one.
//! - A re-hashed domain: the record's domain digests arrive already taken, so
//!   the key is taken over the record exactly once.
//!
//! Implementation detail: `Name` is used by `Fn` alone.

use super::super::{Digest, Domain, Profile, Seal};

/// The full build key of one record, under one profile.
pub fn Fn(
	Profile:Profile::Enum,

	Identity:&super::super::Struct,
) -> Digest::Type {
	let Name = Domain::Name::Fn(
		Domain::Question::Enum::Build,
		&Identity.Schema,
		Profile,
	);

	Seal::Fn(Profile, &Name, Identity)
}
