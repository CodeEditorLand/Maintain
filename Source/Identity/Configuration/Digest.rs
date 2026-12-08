//! # Identity::Configuration::Digest: the configuration digest
//!
//! ## What this is
//!
//! The seal over one configuration value, under the `Configuration` question,
//! the record's schema and one profile.
//!
//! ## Why it exists
//!
//! The configuration digest is the answer to "compiled how", and it is what
//! lets two builds of one revision be compared without reading either one's
//! flags. Sealing the value rather than a formatted string keeps the digest a
//! function of the fields a second language can also read.
//!
//! ## What it refuses
//!
//! - The build key's domain: a configuration digest is never the answer to the
//!   whole-build question.
//! - A rendered summary: the digest is taken over the value, so a summary can
//!   change without a key moving and a field cannot.
//! - A namespace of its own: the name comes from `Domain::Name`, so a schema-2
//!   digest names its profile and cannot be read as a v1 digest.
//!
//! Implementation detail: `Name` is used by `Fn` alone.

use super::super::{Digest, Domain, Profile, Schema, Seal};

/// The configuration digest of one value.
pub fn Fn(
	Schema:Schema::Type,

	Profile:Profile::Enum,

	Configuration:&super::Struct,
) -> Digest::Type {
	let Name = Domain::Name::Fn(
		Domain::Question::Enum::Configuration,
		&Schema,
		Profile,
	);

	Seal::Fn(Profile, &Name, Configuration)
}
