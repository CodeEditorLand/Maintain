//! # Identity::Canonical: the one byte string a digest is taken over
//!
//! ## What this is
//!
//! The canonical serialisation of any typed value in this context: compact
//! JSON, keys in declaration order, no whitespace between tokens, no field
//! omitted. One value yields one string.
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
//! ## What it refuses
//!
//! - A map: `serde_json` would order the keys by insertion or by hash, so every
//!   value here is a struct with a declaration order and nothing else.
//! - A float or a byte array: neither has one spelling in every language, so
//!   the values carry strings, one integer and the occasional null.
//! - A `Result`: these values are fixed structs of strings and integers, so
//!   serialisation cannot fail; a refusal that never fires is not a refusal.
//! - A second format: there is no pretty form here. A human-readable shape is a
//!   projection, built from this string rather than beside it.
//!
//! Implementation detail: `serde_json::to_string` is the whole implementation,
//! and the `expect` is the one place this file states why it cannot fail.

use serde::Serialize;

/// The canonical JSON of one value, byte for byte.
pub fn Fn<Value:Serialize>(Value:&Value) -> String {
	serde_json::to_string(Value)
		.expect("Identity::Canonical: the value is serialisable")
}
