//! # Policy::Schema: the JSON Schema of the policy, derived from its types
//!
//! ## What this is
//!
//! The schema of `Policy.json`, generated from the `Policy` structs by
//! `schemars` instead of maintained beside them, plus the tracked copy of it
//! that is compiled into this binary.
//!
//! ## Why it exists
//!
//! The schema is what an editor, a CI step or a deployed tool reads to learn
//! the file's shape, and a hand-written copy drifts from the types the moment
//! a field is added. Deriving it makes the structs the only authority:
//! `Maintain Policy Schema --Write` regenerates the tracked artifact,
//! `--Check` proves it current, and `--Out` provisions a copy for whatever
//! consumes it.
//!
//! ## What it refuses
//!
//! - A second shape: the schema comes from `crate::Policy::Struct`, never from
//!   a document kept beside it.
//! - A required key: the file may be partial and is merged over the defaults,
//!   so no property is required and a fragment of the file stays valid.
//! - An open object: every object that carries named properties is closed, so a
//!   misspelled key is an error rather than a silently ignored one.
//! - A binary older than the artifact: `--Check` fails until the crate is
//!   rebuilt, so a shipped binary never carries a schema the tree no longer
//!   has.
//!
//! Implementation detail: `Text`, `Tighten`, `Tab` and `Target` are used by
//! `Fn` alone; `POLICY` is the embedded copy the binary prints.

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::json;

use crate::Runtime::Error::{Enum, Result::Type};

/// The tracked artifact, relative to the Land root.
const Artifact:&str = "Element/Maintain/Schema/Policy.schema.json";

/// The prose the artifact carries for a human reader.
const Description:&str = concat!(
	"Schema for Land/Policy.json, generated from the `Policy` structs by ",
	"`Maintain Policy Schema`. Every object is closed to unknown keys, and ",
	"no property is required because the file may be partial and is merged ",
	"over the defaults before a verb sees it."
);

/// The tracked artifact, compiled into the binary.
pub const POLICY:&str = include_str!("../../Schema/Policy.schema.json");

/// Print, write or check the schema of `Policy.json`.
pub fn Fn(
	LandRoot:&Path,
	Write:bool,
	Out:Option<&Path>,
	Check:bool,
) -> Type<()> {
	let Chosen = Out.map(Path::to_path_buf).unwrap_or_else(|| Target(LandRoot));

	if Check {
		let Current = fs::read_to_string(&Chosen).map_err(Enum::IO)?;

		let Generated = Text()?;

		if Current != Generated {
			return Err(Enum::Refused(format!(
				"schema artifact is stale: {} differs from the generated \
				 schema - run `Maintain Policy Schema --Write`",
				Chosen.display()
			)));
		}

		// `POLICY` is the copy this binary was built with, so a mismatch means
		// the artifact moved after the build and the shipped binary is older
		// than the tree.
		if Out.is_none() && POLICY != Current {
			return Err(Enum::Refused(format!(
				"schema artifact is newer than this binary: {} changed after \
				 the build - rebuild before shipping it",
				Chosen.display()
			)));
		}

		println!("  current {}", Chosen.display());

		return Ok(());
	}

	if Write || Out.is_some() {
		let Generated = Text()?;

		if let Some(Parent) = Chosen.parent() {
			fs::create_dir_all(Parent).map_err(Enum::IO)?;
		}

		fs::write(&Chosen, &Generated).map_err(Enum::IO)?;

		println!("  wrote {}", Chosen.display());

		return Ok(());
	}

	print!("{}", POLICY);

	Ok(())
}

/// The schema of `Policy.json`, rendered for the tracked artifact.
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

	let Pretty = serde_json::to_string_pretty(&Value)
		.map_err(|Cause| Enum::Policy(Cause.to_string()))?;

	Ok(Tab(&Pretty))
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

/// Re-indent the pretty rendering with the tabs this tree writes.
fn Tab(Text:&str) -> String {
	let mut Out = String::with_capacity(Text.len() + Text.len() / 8);

	for Line in Text.lines() {
		let Width = Line.len() - Line.trim_start_matches(' ').len();

		for _ in 0..Width / 2 {
			Out.push('\t');
		}

		Out.push_str(&Line[Width..]);

		Out.push('\n');
	}

	Out
}

/// The tracked artifact's path under `LandRoot`.
fn Target(LandRoot:&Path) -> PathBuf { LandRoot.join(Artifact) }
