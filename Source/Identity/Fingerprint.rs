//! # Identity::Fingerprint: the one digest that names a build
//!
//! ## What this is
//!
//! The build key: the seal over the whole record, under the domain
//! `Land.Identity.Build.v1`, as 64 hexadecimal characters.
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
//!
//! Implementation detail: `Domain` is used by `Fn` alone.

/// The domain string every build key is separated by.
const Domain:&str = "Land.Identity.Build.v1";

/// The full build key of one record, as 64 hexadecimal characters.
pub fn Fn(Identity:&super::Struct) -> String {
	super::Seal::Fn(Domain, Identity)
}
