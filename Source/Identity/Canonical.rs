//! # Identity::Canonical: the one byte string a digest is taken over
//!
//! ## What this is
//!
//! The canonical serialisation of a value this context seals, under one named
//! profile: compact JSON with no field omitted, and either declaration order
//! with the `0x0A` separator or sorted object keys with the `0x00` separator.
//! One value and one profile yield one string.
//!
//! ## Why it exists
//!
//! A digest taken over a hand-assembled string drifts the first time a field is
//! renamed, a key is reordered or a separator is chosen differently in another
//! language, and the drift is invisible: both sides still produce 64
//! characters. Serialising the type instead makes the byte string a function of
//! the schema, so Rest, Sky, Wind, Cocoon or an independent implementation can
//! reproduce it from the published vectors and compare, rather than infer.
//!
//! The trait is sealed on purpose. While `Fn` took any `Serialize`, a map, a
//! float or a caller's own type could be handed to it and sealed as though it
//! were the record; the seal now admits exactly the four values this context
//! derives an identity from.
//!
//! ## What it refuses
//!
//! - An arbitrary `Serialize`: `Value` is implemented only for the identity
//!   record, the source snapshot, the configuration and the lockfile text, so a
//!   caller cannot reach a fingerprint with a type of its own.
//! - A map: `serde_json` would order the keys by insertion or by hash, so every
//!   sealed value is a struct with a declaration order and nothing else.
//! - A float or a byte array: neither has one spelling in every language, so
//!   the values carry strings, one integer and the occasional null.
//! - A `Result`: these values are fixed structs of strings and integers, so
//!   serialisation cannot fail; a refusal that never fires is not a refusal.
//! - A second format: there is no pretty form here. A human-readable shape is a
//!   projection, built from this string rather than beside it.
//!
//! Implementation detail: `sealed` is the trait that keeps `Value` closed, and
//! the `str` implementation is here because a lockfile is text rather than a
//! struct.

pub(crate) mod sealed {

	/// The private marker that keeps `Value` closed to this crate.
	pub trait Sealed {}
}

use serde::Serialize;

/// A value this context may seal.
pub trait Value: Serialize + sealed::Sealed {}

/// The canonical bytes of one sealed value, under one profile.
pub fn Fn<Each:Value + ?Sized>(
	Profile:super::Profile::Enum,

	Value:&Each,
) -> String {
	match Profile {
		super::Profile::Enum::Declared => {
			serde_json::to_string(Value)
				.expect("Identity::Canonical: the value is serialisable")
		},

		super::Profile::Enum::Sorted => {
			let Tree = serde_json::to_value(Value)
				.expect("Identity::Canonical: the value is a JSON tree");

			super::Profile::Encoding::Fn(&Tree)
				.expect("Identity::Canonical: a sealed value is canonical")
		},
	}
}

impl sealed::Sealed for str {}

impl Value for str {}
