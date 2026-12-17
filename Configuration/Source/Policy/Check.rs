//! # Policy::Check: the policy file against its own schema
//!
//! ## What this is
//!
//! The validator: `Policy.json` walked against the schema generated from the
//! `Policy` structs, with the first violation named by its JSON path.
//!
//! ## Why it exists
//!
//! The schema is derived from the types and shipped in the binary, but the
//! loader used to enforce only a hand-written list of eleven top-level keys -
//! so a misspelled key inside `cargo`, `npm` or `registry` was silently
//! dropped by serde while the file's own description claimed it was validated.
//! Walking the document against the schema makes that claim true, and it
//! retires the second list: the schema already says which keys exist and that
//! every object is closed.
//!
//! ## What it refuses
//!
//! - An unknown key: a property the schema does not name fails, at any depth.
//! - A wrong type, enum or constant: reported with the path that carries it.
//! - A silent pass: the first violation is an error, not a warning.
//! - A second schema: the document comes from `Policy::Schema::POLICY`, never
//!   from a copy beside this module.
//!
//! Implementation detail: `Walk` and `Kind` are used by `Fn` alone.

use serde_json::Value;

use crate::Runtime::Error::{Enum, Result::Type};

/// Validate one policy document against the embedded schema.
pub fn Fn(Document:&Value) -> Type<()> {
	let Schema:Value = serde_json::from_str(crate::Policy::Schema::Embedded)
		.map_err(|Cause| Enum::Policy(format!("schema: {}", Cause)))?;

	Walk(Document, &Schema, &Schema, "$").map_err(Enum::Policy)
}

/// Walk one value against one schema node, returning the first violation.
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
		(Some(Items), Some(Array)) => {
			for (Index, Each) in Array.iter().enumerate() {
				Walk(Each, Items, Root, &format!("{}[{}]", At, Index))?;
			}
		},

		_ => {},
	}

	Ok(())
}

/// Whether a document value is of one JSON schema type.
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
