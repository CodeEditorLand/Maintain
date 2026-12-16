//! # Identity::Domain::Name: the namespace one question is separated by
//!
//! ## What this is
//!
//! The full domain string for one question, at one schema, under one profile:
//! `Land.Identity.<Question>.v1` for the historical contract, and
//! `Land.Identity.<Question>.v<Schema>.<Profile>` for every other combination.
//!
//! ## Why it exists
//!
//! The v1 vectors publish `Land.Identity.Build.v1`, so schema 1 under the
//! Declared profile has exactly one spelling and it must not move. A schema-2
//! record may be sealed under either profile, and the two must never be
//! confused, so from schema 2 on the namespace names both the schema and the
//! profile - the profile is part of the sealed bytes rather than a note beside
//! them.
//!
//! ## What it refuses
//!
//! - A caller-supplied string: the namespace is built from the question enum,
//!   the schema and the profile, so a typo cannot create a namespace.
//! - A schema-2 name without its profile: two profiles over one record are two
//!   different answers, so a namespace that did not name the profile would let
//!   one stand in for the other.
//! - A renamed v1 namespace: schema 1 under the Declared profile is the
//!   published contract, and its spelling is frozen.
//!
//! Implementation detail: `Type` is read by `Seal` and `Name` alone.

use super::super::{Profile, Schema};

/// The domain string one question is separated by.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Type(String);

/// The namespace of one question, at one schema, under one profile.
pub fn Fn(
	Question:super::Question::Enum,

	Schema:&Schema::Type,

	Profile:Profile::Enum,
) -> Type {
	let Name = match (Schema.Value(), Profile) {
		(1, Profile::Enum::Declared) => {
			format!("Land.Identity.{}.v1", Question.Text())
		},

		(Value, Profile) => {
			format!(
				"Land.Identity.{}.v{Value}.{}",
				Question.Text(),
				Profile.Name()
			)
		},
	};

	Type(Name)
}

impl Type {
	/// The domain string itself.
	pub fn Text(&self) -> &str { &self.0 }
}
