//! # Policy::Schema: the JSON Schema of the policy, derived from its types
//!
//! ## What this is
//!
//! The schema of `Policy.json`, generated from the `Policy` structs by
//! `schemars` instead of maintained beside them, the canonical copy of it
//! inside the crate, the deployed copy the policy file points at, and the
//! copy compiled into this binary.
//!
//! ## Why it exists
//!
//! The schema is what an editor, a CI step or a deployed tool reads to learn
//! the file's shape, and a hand-written copy drifts from the types the moment
//! a field is added. Deriving it makes the structs the only authority:
//! `Maintain Policy Schema --Write` regenerates both copies, `--Check` proves
//! them current, and `--Out` provisions a copy for whatever consumes it.
//!
//! Two copies exist because a schema path has two readers. The crate owns the
//! canonical one, versioned beside the types it describes; the policy file
//! points at a deployed one under `Land/Maintain/`, because `Element` is a
//! submodule and an editor resolves `$schema` through the document's own URI
//! scheme - a path inside a submodule is served by that submodule's SCM view,
//! not by Land's, so the reference has to land on a path Land tracks.
//!
//! ## What it refuses
//!
//! - A second shape: the schema comes from `crate::Policy::Struct`, never from
//!   a document kept beside it.
//! - A required key: the file may be partial and is merged over the defaults,
//!   so no property is required and a fragment of the file stays valid.
//! - An open object: every object that carries named properties is closed, so a
//!   misspelled key is an error rather than a silently ignored one.
//! - A binary older than the types: `--Check` fails until the crate is rebuilt,
//!   so a shipped binary never carries a schema the tree has moved past.
//! - A copy that disagrees: both copies are written from one rendering and both
//!   are checked against it, so the canonical and deployed files cannot drift
//!   apart.
//!
//! Implementation detail: `Text`, `Tighten`, `Pin`, `Tab`, `Place`, `Current`
//! and `Target` are used by `Fn` alone; `POLICY` is the embedded copy the
//! binary prints.

use FactoryMacro::T;
use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::json;

use crate::Runtime::Error::{Enum, Result::Type};

/// The canonical artifact, relative to the Land root.
const Artifact:&str = "Element/Maintain/Schema/Policy.schema.json";

/// The deployed copy `Policy.json` points at, relative to the Land root.
const Deployed:&str = "Maintain/Update/Policy.schema.json";

/// The prose the artifact carries for a human reader.
const Description:&str = concat!(
	"Schema for Land/Policy.json, generated from the `Policy` structs by ",
	"`Maintain Policy Schema`. Every object is closed to unknown keys, and ",
	"no property is required because the file may be partial and is merged ",
	"over the defaults before a verb sees it."
);

/// The canonical artifact, compiled into the binary.
pub const POLICY:&str = include_str!(concat!(
	env!("CARGO_MANIFEST_DIR"),
	"/Schema/Policy.schema.json"
));

/// Print, write or check the schema of `Policy.json`.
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
		if POLICY != Text()? {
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

	print!("{}", POLICY);

	Ok(())
}

/// The schema of `Policy.json`, rendered for both copies.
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

/// Write one rendering to one path.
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

/// Fail unless `At` already holds the generated schema.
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

		serde_json::Value::Array(Items) => {
			for Each in Items {
				Tighten(Each);
			}
		},

		_ => {},
	}
}

/// Pin the format version to the one this build understands.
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
/// The rendering has to be byte-stable under both formatters that can touch
/// the file - `dum Format` (Prettier, which owns `json` here) and an editor's
/// format-on-save (VS Code's own JSON formatter). Prettier preserves the
/// line breaks it is given, so the fixed point is VS Code's: it collapses a
/// short array of scalars to one line and leaves everything else alone, so a
/// file written this way survives either pass unchanged.
fn Render(Value:&serde_json::Value) -> String {
	let mut Out = String::new();

	Write(Value, "", 0, &mut Out);

	Out.push('\n');

	Out
}

/// Write one value at `Indent`, with `Column` characters already on the line.
fn Write(Value:&serde_json::Value, Indent:&str, Column:usize, Out:&mut String) {
	match Value {
		serde_json::Value::Object(Map) if !Map.is_empty() => {
			Out.push_str("{\n");

			let Inner = format!("{}	", Indent);

			let Last = Map.len();

			for (Index, (Key, Each)) in Map.iter().enumerate() {
				Out.push_str(&Inner);

				let Quoted = T!(serde_json::to_string(Key) |> Default);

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

		serde_json::Value::Array(Items) if !Items.is_empty() => {
			let Scalar =
				Items.iter().all(|Each| !Each.is_object() && !Each.is_array());

			let Inline = Items
				.iter()
				.map(|Each| T!(serde_json::to_string(Each) |> Default))
				.collect::<Vec<_>>()
				.join(", ");

			let Inline = format!("[{}]", Inline);

			if Scalar && Column + Inline.len() <= 80 {
				Out.push_str(&Inline);

				return;
			}

			Out.push_str("[\n");

			let Inner = format!("{}	", Indent);

			let Last = Items.len();

			for (Index, Each) in Items.iter().enumerate() {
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

		_ => Out.push_str(&T!(serde_json::to_string(Value) |> Default)),
	}
}

/// One copy's path under `LandRoot`.
fn Target(LandRoot:&Path, Relative:&str) -> PathBuf { LandRoot.join(Relative) }
