//! # KnowledgeDCE::JSON: deterministic JSON, canonical digests and write-if-changed
//!
//! ## Contract
//!
//! - `Object`: a JSON object whose keys are sorted by code unit, so the emitted
//!   bytes do not depend on construction order.
//! - `Canonical`: compact sorted-key JSON, the input to every stage digest.
//! - `Compact` / `Pretty`: compact or two-space pretty JSON with a trailing
//!   newline, byte-compatible with the JavaScript machine's `JSON.stringify`.
//! - `SHA256`: lowercase hex SHA-256 through the shared `Hosted::Digest`
//!   helper.
//! - `WriteIfChanged`: write only when the on-disk bytes differ.
//!
//! ## Limits
//!
//! - Only JSON values the machine emits (objects, arrays, strings, integers,
//!   booleans and null) are used; no floating-point numbers are produced.

use std::{collections::BTreeMap, path::Path};

use serde_json::Value;

/// One JSON object with keys sorted by code unit.
pub fn Object(Entries:Vec<(&str, Value)>) -> Value {

	let mut Pairs:Vec<(String, Value)> = Entries
		.into_iter()
		.map(|(Key, Value)| (Key.to_string(), Value))
		.collect();

	Pairs.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let mut Map = serde_json::Map::with_capacity(Pairs.len());

	for (Key, Value) in Pairs {
		Map.insert(Key, Value);
	}

	Value::Object(Map)
}

/// Recursively sort every object's keys.
pub fn Normalize(Value:Value) -> Value {

	match Value {
		Value::Object(Map) => {
			let mut Pairs:Vec<(String, Value)> = Map
				.into_iter()
				.map(|(Key, Value)| (Key, Normalize(Value)))
				.collect();

			Pairs.sort_by(|Left, Right| Left.0.cmp(&Right.0));

			let mut Out = serde_json::Map::with_capacity(Pairs.len());

			for (Key, Value) in Pairs {
				Out.insert(Key, Value);
			}

			Value::Object(Out)
		},

		Value::Array(Items) => {
			Value::Array(Items.into_iter().map(Normalize).collect())
		},

		Other => Other,
	}
}

/// Stable stringify with recursively sorted object keys (for digests).
pub fn Canonical(Value:&Value) -> String {

	serde_json::to_string(&Normalize(Value.clone())).unwrap_or_default()
}

/// Deterministic compact JSON (sorted keys), no trailing newline.
pub fn Compact(Value:&Value) -> String {

	serde_json::to_string(&Normalize(Value.clone())).unwrap_or_default()
}

/// Deterministic pretty JSON (two spaces, sorted keys) with a trailing newline.
pub fn Pretty(Value:&Value) -> String {

	format!(
		"{}\n",

		serde_json::to_string_pretty(&Normalize(Value.clone()))
			.unwrap_or_default()
	)
}

/// Lowercase hex SHA-256 of a UTF-8 string.
pub fn SHA256(Text:&str) -> String {

	Hosted::Digest::Bytes::Fn(Text.as_bytes())
}

/// Read one repo-relative UTF-8 file.
pub fn ReadText(Root:&Path, Relative:&str) -> Result<String, String> {

	let Path = super::Contract::Join(Root, Relative);

	std::fs::read_to_string(&Path)
		.map_err(|Cause| format!("{}: {Cause}", Path.display()))
}

/// Write `Text` only when the on-disk bytes differ; returns `true` when
/// written.
pub fn WriteIfChanged(Path:&Path, Text:&str) -> Result<bool, String> {

	if let Ok(Existing) = std::fs::read_to_string(Path) {
		if Existing == Text {
			return Ok(false);
		}
	}

	if let Some(Parent) = Path.parent() {
		std::fs::create_dir_all(Parent)
			.map_err(|Cause| format!("{}: {Cause}", Parent.display()))?;
	}

	std::fs::write(Path, Text.as_bytes())
		.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;

	Ok(true)
}

/// A JSON string value.
pub fn Text(Value:&str) -> Value { Value::String(Value.to_string()) }

/// A JSON string array.
pub fn Strings(Items:&[String]) -> Value {

	Value::Array(Items.iter().map(|Each| Value::String(Each.clone())).collect())
}

/// A JSON object from a sorted string map.
pub fn StrMap(Map:&BTreeMap<String, String>) -> Value {

	Value::Object(
		Map.iter()
			.map(|(Key, Entry)| (Key.clone(), Value::String(Entry.clone())))
			.collect(),
	)
}

/// A JSON object from a sorted integer map.
pub fn CountMap(Map:&BTreeMap<String, usize>) -> Value {

	Value::Object(
		Map.iter()
			.map(|(Key, Count)| (Key.clone(), Value::from(*Count as u64)))
			.collect(),
	)
}

/// A nullable string value.
pub fn Nullable(Value:&Option<String>) -> Value {

	match Value {
		Some(Each) => Value::String(Each.clone()),

		None => Value::Null,
	}
}

/// A JSON string literal (quoted) for a define value.
pub fn Literal(Value:&str) -> String {

	serde_json::to_string(Value).unwrap_or_default()
}

/// Look up a key in a JSON object, `None` when absent or not an object.
pub fn Get<'a>(Value:&'a Value, Key:&str) -> Option<&'a Value> {

	Value.get(Key)
}
