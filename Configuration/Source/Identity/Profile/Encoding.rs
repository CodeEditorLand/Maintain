//! # Identity::Profile::Encoding: the sorted canonical bytes of a JSON tree
//!
//! ## What this is
//!
//! Compact JSON with object keys sorted, no whitespace between tokens, strings
//! written as UTF-8 rather than escaped, and only the values the sorted
//! contract allows: null, booleans, integers in the portable range, strings,
//! arrays and objects with ASCII keys.
//!
//! ## Why it exists
//!
//! The recorded digests were published over exactly this encoding, and a Rust
//! implementation that used `serde_json`'s defaults would disagree on key order
//! and on non-ASCII strings without failing - both sides still produce 64
//! characters. Writing the encoding here, and replaying the recorded vectors
//! against it, is what turns "the profiles are equivalent" from an assumption
//! into a test.
//!
//! ## What it refuses
//!
//! - A float: `1.0` and `1` have different spellings in different languages, so
//!   the contract carries integers only.
//! - An integer outside `+/- (2^53 - 1)`: a wider value has no portable
//!   spelling, so it is refused rather than rounded.
//! - A non-ASCII object key: the key is compared across languages, and an
//!   escaped and an unescaped spelling would sort differently.
//! - A duplicate key: `serde_json` collapses it before this function sees the
//!   tree, so the strict parser that produces the tree is where it is refused.
//! - A pretty form: there is one encoding, and indentation is not part of it.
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
