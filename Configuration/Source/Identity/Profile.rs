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

pub mod Encoding {

	//! # Identity::Profile::Encoding: the sorted canonical bytes of a JSON tree
	//!
	//! ## What this is
	//!
	//! Compact JSON with object keys sorted, no whitespace between tokens,
	//! strings written as UTF-8 rather than escaped, and only the values the
	//! sorted contract allows: null, booleans, integers in the portable range,
	//! strings, arrays and objects with ASCII keys.
	//!
	//! ## Why it exists
	//!
	//! The recorded digests were published over exactly this encoding, and a
	//! Rust implementation that used `serde_json`'s defaults would disagree on
	//! key order and on non-ASCII strings without failing - both sides still
	//! produce 64 characters. Writing the encoding here, and replaying the
	//! recorded vectors against it, is what turns "the profiles are equivalent"
	//! from an assumption into a test.
	//!
	//! ## What it refuses
	//!
	//! - A float: `1.0` and `1` have different spellings in different
	//!   languages, so the contract carries integers only.
	//! - An integer outside `+/- (2^53 - 1)`: a wider value has no portable
	//!   spelling, so it is refused rather than rounded.
	//! - A non-ASCII object key: the key is compared across languages, and an
	//!   escaped and an unescaped spelling would sort differently.
	//! - A duplicate key: `serde_json` collapses it before this function sees
	//!   the tree, so the strict parser that produces the tree is where it is
	//!   refused.
	//! - A pretty form: there is one encoding, and indentation is not part of
	//!   it.
	//!
	//! Implementation detail: `Write` and `Escape` are used by `Fn` alone.

	use serde_json::Value;

	use super::super::Error;

	/// The largest integer the contract calls portable.
	const Portable:i64 = 9007199254740991;

	/// The canonical bytes of one JSON tree.
	pub fn Fn(Value:&Value) -> Error::Result::Type<String> {
		let mut Out = String::new();

		Write(&mut Out, Value)?;

		Ok(Out)
	}

	/// Write one value, in canonical order, into the output.
	fn Write(Out:&mut String, Value:&Value) -> Error::Result::Type<()> {
		match Value {
			Value::Null => Out.push_str("null"),

			Value::Bool(Each) => {
				match Each {
					true => Out.push_str("true"),

					false => Out.push_str("false"),
				};
			},

			Value::Number(Each) => {
				let Integer = Each.as_i64().ok_or_else(|| {
					Error::Enum::Refused(format!(
						"{Each} is not an integer the contract can spell"
					))
				})?;

				match Integer.unsigned_abs() > Portable as u64 {
					true => {
						return Err(Error::Enum::Refused(format!(
							"{Integer} is outside the portable integer range"
						)));
					},

					false => {},
				}

				Out.push_str(&Integer.to_string());
			},

			Value::String(Each) => Escape(Out, Each),

			Value::Array(Each) => {
				Out.push('[');

				for (Index, Item) in Each.iter().enumerate() {
					match Index {
						0 => {},

						_ => Out.push(','),
					}

					Write(Out, Item)?;
				}

				Out.push(']');
			},

			Value::Object(Each) => {
				let mut Keys:Vec<&String> = Each.keys().collect();

				Keys.sort();

				Out.push('{');

				for (Index, Key) in Keys.into_iter().enumerate() {
					match Key.is_ascii() {
						true => {},

						false => {
							return Err(Error::Enum::Refused(format!(
								"{Key:?} is not an ASCII object key"
							)));
						},
					}

					match Index {
						0 => {},

						_ => Out.push(','),
					}

					Escape(Out, Key);

					Out.push(':');

					match Each.get(Key) {
						Some(Value) => {
							Write(Out, Value)?;
						},

						None => {},
					}
				}

				Out.push('}');
			},
		}

		Ok(())
	}

	/// One string, escaped the way the sorted contract escapes one.
	fn Escape(Out:&mut String, Value:&str) {
		Out.push('"');

		for Each in Value.chars() {
			match Each {
				'"' => Out.push_str("\\\""),

				'\\' => Out.push_str("\\\\"),

				'\u{08}' => Out.push_str("\\b"),

				'\u{0C}' => Out.push_str("\\f"),

				'\n' => Out.push_str("\\n"),

				'\r' => Out.push_str("\\r"),

				'\t' => Out.push_str("\\t"),

				Each if (Each as u32) < 0x20 => {
					Out.push_str(&format!("\\u{:04x}", Each as u32));
				},

				Each => Out.push(Each),
			}
		}

		Out.push('"');
	}
}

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
