//! # Policy::Check: the policy file against its own schema
//!
//! ## Contract
//!
//! - `Fn(<Document>) -> Type<()>`: walk one parsed policy document against the
//!   schema embedded in `Policy::Schema::Embedded` and return the first
//!   violation, prefixed with its JSON path.
//! - `MUST` refuse an unknown key at any depth: a property the schema does not
//!   name fails when the object is closed (mechanism: `Result` from `Walk`).
//! - `MUST` refuse a wrong type, a value outside an `enum`, a value not equal
//!   to a `const`, and a `oneOf` that does not match exactly one branch
//!   (mechanism: `Result` from `Walk`).
//! - `MUST NOT` carry a second schema: the document is read from
//!   `Policy::Schema::Embedded`, never from a copy beside this module.
//!
//! ## Limits
//!
//! - Enforces only `$ref`, `oneOf`, `const`, `enum`, `type`, `properties`,
//!   `additionalProperties` and `items`; every other schema keyword is ignored,
//!   and an unrecognised `type` name matches every value.
//! - Does not enforce `minimum` or `format`: the generated schema constrains
//!   `Concurrency` and `Timeout` with `minimum: 0`, and the `u32`/`u64` type
//!   rejects a negative value only when `Policy::Load` deserializes.
//!
//! Because: serde drops an unknown key silently, so the document is walked
//! against the embedded schema instead of a hand-written key list.
//!
//! Implementation detail: `Walk` and `Kind` are used by `Fn` alone.

use serde_json::Value;

use crate::Runtime::Error::{Enum, Result::Type};

/// Validate one policy document against the embedded schema.
///
/// `Document` is the parsed JSON value; the first violation is returned with
/// the JSON path that carries it.
///
/// # Errors
///
/// Returns `Enum::Policy` when the embedded schema does not parse or when
/// `Document` violates the schema.
pub fn Fn(Document:&Value) -> Type<()> {
	let Schema:Value = serde_json::from_str(crate::Policy::Schema::Embedded)
		.map_err(|Cause| Enum::Policy(format!("schema: {}", Cause)))?;

	Walk(Document, &Schema, &Schema, "$").map_err(Enum::Policy)
}

/// Walk one value against one schema node, resolving `$ref` against `Root`
/// and prefixing any violation with `At`.
fn Walk(
	Document:&Value,

	Schema:&Value,

	Root:&Value,

	At:&str,
) -> Result<(), String> {
	match M!(Schema |> Key("$ref") |> Texted) {
		Some(Reference) => {
			let Name = Reference.trim_start_matches("#/$defs/");

			let Target =
				M!(Root |> Key("$defs") |> Child(Name)).ok_or_else(|| {
					format!("{}: unresolved reference {}", At, Reference)
				})?;

			return Walk(Document, Target, Root, At);
		},

		None => {},
	}

	match M!(Schema |> Key("oneOf") |> Listed) {
		Some(Branches) => {
			let Matched = Branches
				.iter()
				.filter(|Each| Walk(Document, Each, Root, At).is_ok())
				.count();

			if Matched != 1 {
				return Err(format!(
					"{}: {} of {} alternatives matched",
					At,
					Matched,
					Branches.len()
				));
			}

			return Ok(());
		},

		None => {},
	}

	match M!(Schema |> Key("const")) {
		Some(Const) => {
			match Document != Const {
				true => return Err(format!("{}: expected {}", At, Const)),

				false => {},
			}
		},

		None => {},
	}

	match M!(Schema |> Key("enum") |> Listed) {
		Some(Allowed) => {
			match Allowed.contains(Document) {
				true => {},

				false => {
					return Err(format!(
						"{}: {} is not one of {}",
						At,
						Document,
						Value::Array(Allowed.clone())
					));
				},
			}
		},

		None => {},
	}

	match M!(Schema |> Key("type")) {
		Some(Types) => {
			let Wanted:Vec<&str> = match Types {
				Value::String(One) => vec![One.as_str()],

				Value::Array(Many) => {
					Many.iter().filter_map(|Each| Each.as_str()).collect()
				},

				_ => Vec::new(),
			};

			if !Wanted.is_empty()
				&& !Wanted.iter().any(|Each| Kind(Document, Each))
			{
				return Err(format!(
					"{}: {} is not {}",
					At,
					Document,
					Wanted.join(" or ")
				));
			}
		},

		None => {},
	}

	match M!(Schema |> Key("properties") |> Objected) {
		Some(Properties) => {
			let Object = Document
				.as_object()
				.ok_or_else(|| format!("{}: expected an object", At))?;

			let Closed = M!(Schema |> Key("additionalProperties"))
				== Some(&Value::Bool(false));

			for (Key, Each) in Object {
				match Properties.get(Key) {
					Some(Found) => {
						Walk(Each, Found, Root, &format!("{}.{}", At, Key))?;
					},

					None => {
						if Closed {
							return Err(format!(
								"{}: unknown key '{}'",
								At, Key
							));
						}
					},
				}
			}
		},

		None => {},
	}

	match (M!(Schema |> Key("items")), M!(Document |> Arrayed)) {
		(Some(Item), Some(Array)) => {
			for (Index, Each) in Array.iter().enumerate() {
				Walk(Each, Item, Root, &format!("{}[{}]", At, Index))?;
			}
		},

		_ => {},
	}

	Ok(())
}

/// Whether a document value is of one JSON schema type; an unrecognised
/// type name matches every value.
fn Kind(Document:&Value, Wanted:&str) -> bool {
	match Wanted {
		"object" => Document.is_object(),

		"array" => Document.is_array(),

		"string" => Document.is_string(),

		"integer" => Document.is_i64() || Document.is_u64(),

		"number" => Document.is_number(),

		"boolean" => Document.is_boolean(),

		"null" => Document.is_null(),

		_ => true,
	}
}
