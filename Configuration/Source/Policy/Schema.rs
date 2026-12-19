//! # Policy::Schema: the JSON Schema of the policy, derived from its types
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Write>, <Out>, <Check>) -> Type<()>`: print, write or
//!   check the schema of `Policy.json`.
//! - `Text() -> Type<String>`: render the schema of `Policy::Struct` with
//!   `schemars`, a title, a description and the pinned version.
//! - `Embedded`: the canonical artifact compiled into the binary.
//! - `MUST` derive the schema from `Policy::Struct`, never from a document kept
//!   beside it.
//! - `MUST` leave no property required and close every object that names
//!   properties (mechanism: `Tighten` removes `required` and sets
//!   `additionalProperties: false`).
//! - Refuses a stale copy: `Current` returns `Enum::Refused` when the file
//!   differs from `Text()` (mechanism: `Result`).
//! - Refuses a binary older than the types: `--Check` without `--Out` returns
//!   `Enum::Refused` when `Embedded` differs from `Text()`.
//!
//! ## Limits
//!
//! - `Write` is not consulted when `Out` is set: an `Out` path is written
//!   unless `Check` is also set.
//! - With `Out`, `Check` checks only that path; the embedded copy and the two
//!   repository copies are checked only without `Out`.
//!
//! Because: a hand-written schema drifts from the types the moment a field
//! is added, so the structs are the only authority.
//!
//! Cohesive mechanism: `Fn`, `Text` and `Embedded` share one rendering:
//! `Text` renders it, `Embedded` is the compiled copy and `Fn` prints,
//! writes or checks it.
//!
//! Implementation detail: `Artifact`, `Deployed`, `Description`, `Place`,
//! `Current`, `Tighten`, `Pin`, `Render`, `Write` and `Target` are used by
//! `Fn` and `Text` alone.

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::json;

use crate::Runtime::Error::{Enum, Result::Type};

/// The canonical artifact, relative to the Land root.
const Artifact:&str = "Element/Maintain/Schema/Policy.schema.json";

/// The deployed copy of the schema, relative to the Land root, for a policy
/// file's `$schema` to reference.
const Deployed:&str = "Maintain/Update/Policy.schema.json";

/// The prose the artifact carries for a human reader.
const Description:&str = concat!(
	"Schema for Land/Policy.json, generated from the `Policy` structs by ",
	"`Maintain Policy Schema`. Every object is closed to unknown keys, and ",
	"no property is required because the file may be partial and is merged ",
	"over the defaults before a verb sees it."
);

/// The canonical artifact, compiled into the binary.
pub const Embedded:&str = include_str!(concat!(
	env!("CARGO_MANIFEST_DIR"),
	"/Schema/Policy.schema.json"
));

/// Print, write or check the schema of `Policy.json`.
///
/// With `Out`, `Check` compares that path with the generated schema and
/// otherwise the path is written. Without `Out`, `Check` compares the
/// embedded copy and both repository copies, `Write` regenerates both
/// repository copies, and neither flag prints `Embedded`.
///
/// # Errors
///
/// Returns `Enum::IO` when a schema file cannot be read or written, and
/// `Enum::Refused` when a checked copy differs from `Text()` or when the
/// embedded copy is older than the generated schema.
pub fn Fn(
	LandRoot:&Path,

	Write:bool,

	Out:Option<&Path>,

	Check:bool,
) -> Type<()> {
	match Out {
		Some(Chosen) => {
			return match Check {
				true => Current(Chosen),

				false => {
					let Generated = Text()?;

					Place(Chosen, &Generated)
				},
			};
		},

		None => {},
	}

	if Check {
		// The binary's copy is the artifact as of the last build, so a
		// mismatch here means the types moved and the crate was not rebuilt.
		if Embedded != Text()? {
			return Err(Enum::Refused(
				"schema types are newer than this binary - rebuild before \
				 shipping it"
					.to_string(),
			));
		}

		Current(&Target(LandRoot, Artifact))?;

		Current(&Target(LandRoot, Deployed))?;

		return Ok(());
	}

	if Write {
		let Generated = Text()?;

		Place(&Target(LandRoot, Artifact), &Generated)?;

		Place(&Target(LandRoot, Deployed), &Generated)?;

		return Ok(());
	}

	print!("{}", Embedded);

	Ok(())
}

/// The schema of `Policy.json`, rendered for both copies.
///
/// # Errors
///
/// Returns `Enum::Policy` when the generated schema cannot be serialised or
/// its root is not an object.
pub fn Text() -> Type<String> {
	let Root = schemars::schema_for!(crate::Policy::Struct);

	let mut Value = serde_json::to_value(&Root)
		.map_err(|Cause| Enum::Policy(Cause.to_string()))?;

	let Object = Value.as_object_mut().ok_or_else(|| {
		Enum::Policy("the generated schema is not an object".to_string())
	})?;

	Object.insert("title".to_string(), json!("Land Update Policy"));

	Object.insert("description".to_string(), json!(Description));

	Tighten(&mut Value);

	Pin(&mut Value);

	Ok(Render(&Value))
}

/// Write one rendering to one path, creating its parent directory and
/// printing the path written.
///
/// # Errors
///
/// Returns `Enum::IO` when the directory or the file cannot be written.
fn Place(At:&Path, Generated:&str) -> Type<()> {
	match At.parent() {
		Some(Parent) => {
			fs::create_dir_all(Parent).map_err(Enum::IO)?;
		},

		None => {},
	}

	fs::write(At, Generated).map_err(Enum::IO)?;

	println!("  wrote {}", At.display());

	Ok(())
}

/// Fail unless `At` already holds the generated schema, and print the path
/// when it does.
///
/// # Errors
///
/// Returns `Enum::IO` when `At` cannot be read, and `Enum::Refused` when it
/// differs from `Text()`.
fn Current(At:&Path) -> Type<()> {
	let Held = fs::read_to_string(At).map_err(Enum::IO)?;

	if Held != Text()? {
		return Err(Enum::Refused(format!(
			"schema artifact is stale: {} differs from the generated schema - \
			 run `Maintain Policy Schema --Write`",
			At.display()
		)));
	}

	println!("  current {}", At.display());

	Ok(())
}

/// Close every object that names properties and drop every `required` list.
fn Tighten(Value:&mut serde_json::Value) {
	match Value {
		serde_json::Value::Object(Map) => {
			let Named = Map.contains_key("properties");

			for (_, Each) in Map.iter_mut() {
				Tighten(Each);
			}

			if Named {
				Map.remove("required");

				Map.insert(
					"additionalProperties".to_string(),
					serde_json::Value::Bool(false),
				);
			}
		},

		serde_json::Value::Array(Item) => {
			for Each in Item {
				Tighten(Each);
			}
		},

		_ => {},
	}
}

/// Pin the top-level `version` property to `Policy::Fallback::Version::Const`.
fn Pin(Value:&mut serde_json::Value) {
	let Properties =
		match Value.get_mut("properties").and_then(|Each| Each.as_object_mut())
		{
			Some(Found) => Found,

			None => return,
		};

	let Version = match Properties
		.get_mut("version")
		.and_then(|Each| Each.as_object_mut())
	{
		Some(Found) => Found,

		None => return,
	};

	Version.clear();

	Version.insert("type".to_string(), json!("integer"));

	Version.insert(
		"const".to_string(),
		json!(crate::Policy::Fallback::Version::Const),
	);
}

/// Render the schema the way this tree writes JSON: tabs, a trailing newline,
/// and a short array of scalars on one line.
///
/// The output must stay byte-stable under `dum Format` (Prettier) and an
/// editor's format-on-save, so a short array of scalars is collapsed the way
/// VS Code collapses it and every other line break is fixed.
fn Render(Value:&serde_json::Value) -> String {
	let mut Out = String::new();

	Write(Value, "", 0, &mut Out);

	Out.push('\n');

	Out
}

/// Write one value at `Indent`, with `Column` characters already on the line;
/// a short array of scalars stays inline when it fits in 80 columns.
fn Write(Value:&serde_json::Value, Indent:&str, Column:usize, Out:&mut String) {
	match Value {
		serde_json::Value::Object(Map) if !Map.is_empty() => {
			Out.push_str("{\n");

			let Inner = format!("{}	", Indent);

			let Last = Map.len();

			for (Index, (Key, Each)) in Map.iter().enumerate() {
				Out.push_str(&Inner);

				let Quoted = M!(serde_json::to_string(Key) |> Default);

				Out.push_str(&Quoted);

				Out.push_str(": ");

				Write(Each, &Inner, Inner.len() + Quoted.len() + 2, Out);

				if Index + 1 < Last {
					Out.push(',');
				}

				Out.push('\n');
			}

			Out.push_str(Indent);

			Out.push('}');
		},

		serde_json::Value::Object(_) => Out.push_str("{}"),

		serde_json::Value::Array(Item) if !Item.is_empty() => {
			let Scalar =
				Item.iter().all(|Each| !Each.is_object() && !Each.is_array());

			let Inline = Item
				.iter()
				.map(|Each| M!(serde_json::to_string(Each) |> Default))
				.collect::<Vec<_>>()
				.join(", ");

			let Inline = format!("[{}]", Inline);

			if Scalar && Column + Inline.len() <= 80 {
				Out.push_str(&Inline);

				return;
			}

			Out.push_str("[\n");

			let Inner = format!("{}	", Indent);

			let Last = Item.len();

			for (Index, Each) in Item.iter().enumerate() {
				Out.push_str(&Inner);

				Write(Each, &Inner, Inner.len(), Out);

				if Index + 1 < Last {
					Out.push(',');
				}

				Out.push('\n');
			}

			Out.push_str(Indent);

			Out.push(']');
		},

		serde_json::Value::Array(_) => Out.push_str("[]"),

		_ => Out.push_str(&M!(serde_json::to_string(Value) |> Default)),
	}
}

/// One copy's path under `LandRoot`.
fn Target(LandRoot:&Path, Relative:&str) -> PathBuf { LandRoot.join(Relative) }
