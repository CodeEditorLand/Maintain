//! # Identity::Schema: the version a record is written against
//!
//! ## What this is
//!
//! The schema number of an identity record, as a value that can only hold one
//! of the versions this context defines, together with `CURRENT`, the version a
//! new capture writes.
//!
//! ## Why it exists
//!
//! The number decides which canonical profile and which domain namespace a
//! record is sealed under, so a record that states `3` is not a record this
//! context can read - and a record that states `0` is not a record at all.
//! While the field was a bare `u32` a caller could write any number and every
//! reader had to re-check it; the check belongs where the value is made.
//!
//! Version 1 is the published contract: the eight vectors in
//! `Fixture/Cases.json`, declaration order, the `0x0A` separator and the
//! `Land.Identity.*.v1` domains. Version 2 is the successor: the same record
//! shape, a profile chosen explicitly, and a domain namespace that names the
//! schema and the profile.
//!
//! ## What it refuses
//!
//! - Version 0: a record written against nothing has no canonical form.
//! - An unlisted version: a number this context has not defined is a record it
//!   cannot read, so it is refused rather than interpreted as the nearest one.
//! - A non-integer: the field is a number, and a string that looks like one is
//!   a different wire type.
//!
//! Implementation detail: `Known` is used by `Fn` and `Deserialize` alone.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The schema versions this context can read.
const Known:[u32; 2] = [1, 2];

/// The schema number of one identity record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Type(u32);

impl Type {
	/// The schema a new capture writes.
	pub const CURRENT:Type = Type(2);

	/// The schema this number names, or none when it names one this context
	/// has not defined.
	pub fn Fn(Value:u32) -> Option<Type> {
		match Known.contains(&Value) {
			true => Some(Type(Value)),

			false => None,
		}
	}

	/// The number itself.
	pub fn Value(&self) -> u32 { self.0 }
}

impl std::fmt::Display for Type {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(Formatter, "{}", self.0)
	}
}

impl Serialize for Type {
	fn serialize<Each:Serializer>(
		&self,

		Serializer:Each,
	) -> Result<Each::Ok, Each::Error> {
		Serializer.serialize_u32(self.0)
	}
}

impl<'De> Deserialize<'De> for Type {
	fn deserialize<Each:Deserializer<'De>>(
		Deserializer:Each,
	) -> Result<Type, Each::Error> {
		let Value = u32::deserialize(Deserializer)?;

		match Type::Fn(Value) {
			Some(Each) => Ok(Each),

			None => {
				Err(serde::de::Error::custom(format!(
					"{Value} is not a schema this context defines"
				)))
			},
		}
	}
}
