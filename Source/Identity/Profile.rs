//! # Identity::Profile: how one value becomes canonical bytes
//!
//! ## What this is
//!
//! Two named canonicalisation contracts, and the one function each of them
//! states: the separator between a domain and its value, the canonical bytes of
//! a value, and the digest those bytes produce.
//!
//! ## Why it exists
//!
//! Two implementations already existed and disagreed without saying so. This
//! context publishes declaration order and a `0x0A` separator; the recorded
//! sorted vectors publish sorted object keys and a `0x00` separator. Both
//! produce 64 characters, so a consumer that assumed the wrong one got a
//! plausible digest of the wrong bytes. Naming the profile makes the choice
//! explicit, and a schema-2 record names the profile in its domain namespace,
//! so two profiles can never be mistaken for one another after the fact.
//!
//! ## What it refuses
//!
//! - A third profile: two contracts are published, and a third would need its
//!   own vectors before it could be named.
//! - An unnamed profile: `Name` is what enters a schema-2 domain, so a profile
//!   that could not spell itself could not be sealed.
//! - A shared separator: each profile states its own byte, because the
//!   separator is part of the contract rather than a formatting choice.
//! - A declaration order for a JSON tree: a tree has no declaration, so
//!   `Canonical` under `Declared` serialises it as it stands and is used only
//!   by a caller that already holds canonical order.
//!
//! Implementation detail: `Name` and `Separator` are read by `Domain::Name`
//! and `Seal` alone.

pub mod Encoding;

use super::{Digest, Error, Seal};

/// One published canonicalisation contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Enum {
	/// Declaration order, compact JSON, the `0x0A` separator - the v1 contract.
	Declared,

	/// Sorted object keys, compact JSON, the `0x00` separator.
	Sorted,
}

impl Enum {
	/// The profile's name, as a schema-2 domain namespace spells it.
	pub fn Name(&self) -> &'static str {
		match self {
			Enum::Declared => "Declared",

			Enum::Sorted => "Sorted",
		}
	}

	/// The one byte between the domain and the canonical value.
	pub fn Separator(&self) -> u8 {
		match self {
			Enum::Declared => 0x0A,

			Enum::Sorted => 0x00,
		}
	}

	/// The profile's canonical bytes of a JSON tree.
	///
	/// The Declared arm serialises the tree as it stands: declaration order is
	/// a property of a typed record, and a tree has none. The Sorted arm is the
	/// published sorted contract and validates the tree it is given.
	pub fn Canonical(
		&self,

		Value:&serde_json::Value,
	) -> Error::Result::Type<String> {
		match self {
			Enum::Declared => {
				serde_json::to_string(Value).map_err(|Each| {
					Error::Enum::Refused(format!(
						"Identity::Profile: a JSON tree serialises: {Each}"
					))
				})
			},

			Enum::Sorted => self::Encoding::Fn(Value),
		}
	}

	/// The digest of a recorded foreign domain and a JSON tree.
	///
	/// This is the entry point the recorded sorted vectors are replayed
	/// through: their contract is defined over JSON, so the value is a tree
	/// rather than one of this context's sealed types. It is deliberately not
	/// the path `Fingerprint` and `Seal` take, so an arbitrary `Serialize`
	/// still cannot reach a build key.
	pub fn Contract(
		&self,

		Domain:&str,

		Value:&serde_json::Value,
	) -> Error::Result::Type<Digest::Type> {
		let Canonical = self.Canonical(Value)?;

		Ok(Seal::Bytes(*self, Domain.as_bytes(), &Canonical))
	}
}
