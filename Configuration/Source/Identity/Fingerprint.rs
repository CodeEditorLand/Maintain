//! # Identity::Fingerprint: the one digest that names a build
//!
//! ## What this is
//!
//! The build key: the seal over the whole record, under the `Build` question,
//! the record's own schema and the `Declared` profile, as a `Digest`.
//!
//! ## Why it exists
//!
//! The build key is the only identity a cache, an evaluation record or another
//! Element may address this build by. Taking it over the record rather than
//! over a rendered name is what keeps it independent of naming: the console
//! string can change shape without a single key moving. Domain separation keeps
//! it from ever colliding with a digest of the same bytes taken for another
//! purpose: a revision digest and a build key are different questions about
//! different data.
//!
//! `Fn` is the default: the profile `Capture` writes, so a record that does not
//! state a profile is read the way it was produced. `Under` states one
//! explicitly, which is what a schema-2 record sealed by another implementation
//! needs.
//!
//! ## What it refuses
//!
//! - A short digest: twelve characters are a projection for a console, and a
//!   shortened key is never returned here.
//! - A digest of a digest: the key is taken over the canonical record and
//!   nothing else, so it can never include itself or the artifact it names.
//! - A per-domain recomputation: this key answers for the whole record. The
//!   domain digests arrive already taken, so two builds can be compared domain
//!   by domain without this function knowing what any of them read.
//! - A naming input: `Edition`, `Evaluation`, `Target` and `ArtifactRole` are
//!   projections and never reach the seal.
//! - A guessed profile: the default is named here, and `Under` is the only way
//!   to state another.
//!
//! Implementation detail: `Under` is the one definition of the key; `Fn` is the
//! default profile's name for it.

pub mod Under {

	//! # Identity::Fingerprint::Under: the build key under a stated profile
	//!
	//! ## What this is
	//!
	//! The seal over the whole record under one profile the caller names, with
	//! the domain namespace derived from the record's own schema and that
	//! profile.
	//!
	//! ## Why it exists
	//!
	//! A schema-2 record may be sealed under either published profile, and the
	//! two answers must be distinguishable after the fact. The namespace
	//! `Land.Identity.Build.v<Schema>.<Profile>` is what makes them so: a
	//! Sorted key and a Declared key over one record are different questions,
	//! and neither can be read as the other.
	//!
	//! ## What it refuses
	//!
	//! - A profile without a schema: the record states its schema, and the
	//!   namespace names both, so the key is a function of the record and not
	//!   of a caller's guess.
	//! - A domain of its own: the namespace is `Domain::Name::Fn`, so this file
	//!   cannot spell one.
	//! - A re-hashed domain: the record's domain digests arrive already taken,
	//!   so the key is taken over the record exactly once.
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
}

use super::{Digest, Profile};

/// The full build key of one record, under the `Declared` profile.
pub fn Fn(Identity:&super::Struct) -> Digest::Type {
	Under::Fn(Profile::Enum::Declared, Identity)
}
