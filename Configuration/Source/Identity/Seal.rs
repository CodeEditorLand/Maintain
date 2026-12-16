//! # Identity::Seal: one domain, one separator, one digest
//!
//! ## What this is
//!
//! SHA-256 over a typed domain namespace, the profile's separator and the
//! canonical bytes of one sealed value, written as a `Digest`.
//!
//! ## Why it exists
//!
//! Every digest in this context is the same act over different data - a source
//! snapshot, a dependency resolution, a configuration, the whole record - and
//! doing it once means the separator, the encoding and the hex case cannot
//! differ between them. Domain separation is what keeps a revision digest from
//! ever standing in for a build key taken over the same bytes: they answer
//! different questions about different data.
//!
//! The domain is a `Domain::Name::Type` rather than a `&str` because a typo in
//! a string literal used to be a new namespace with no compile error, and the
//! namespace is now built from a question, a schema and a profile.
//!
//! ## What it refuses
//!
//! - A short digest: `Digest::Type` is 64 characters, and a shortened key is
//!   never returned here.
//! - A digest of a digest: the seal is taken over the canonical value and
//!   nothing else, so it can never include itself or the artifact it names.
//! - An untyped domain: the namespace comes from `Domain::Name`, so a caller
//!   cannot invent one.
//! - A second separator: the profile states the one byte between the domain and
//!   the value, and it is the only byte there.
//!
//! Implementation detail: `Bytes` is used by `Fn` and by
//! `Profile::Contract` alone.

use super::{Canonical, Digest, Domain, Profile};

/// The domain-separated digest of one sealed value.
pub fn Fn<Each:Canonical::Value + ?Sized>(
	Profile:Profile::Enum,

	Domain:&Domain::Name::Type,

	Value:&Each,
) -> Digest::Type {
	Bytes(Profile, Domain.Text().as_bytes(), &Canonical::Fn(Profile, Value))
}

/// The domain-separated digest of a recorded foreign domain and canonical text.
pub(crate) fn Bytes(
	Profile:Profile::Enum,

	Domain:&[u8],

	Canonical:&str,
) -> Digest::Type {
	let mut Preimage = Vec::with_capacity(Domain.len() + 1 + Canonical.len());

	Preimage.extend_from_slice(Domain);

	Preimage.push(Profile.Separator());

	Preimage.extend_from_slice(Canonical.as_bytes());

	Digest::Type::Fn(&Preimage)
}
