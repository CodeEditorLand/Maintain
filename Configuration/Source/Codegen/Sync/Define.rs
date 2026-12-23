//! # Codegen::Sync::Define: the define mirror from Derive::Define
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact>`: read the `Build::Define::Table`
//!   constant through `Derive::Define::Extract`, render `Defines.ts` (the table
//!   plus `ResolveDefines`) and return its path and text.
//! - `MUST` sort the rows by `Define` so the mirror is independent of
//!   declaration order (mechanism: `sort_by`).
//! - `MUST` derive the rows from the syntax-aware extractor, never from a regex
//!   over the file text (mechanism: the one extract call).
//! - `MUST` refuse an empty table naming the source path (mechanism: empty
//!   check mapped to `Enum::Manifest`).
//! - `MUST` render through the sibling `Defines.ts` skeleton and the TypeScript
//!   `Syntactic::TypeScript::Machine`: the `DefineTable` rows are composed as a
//!   `Model::Value::Array` of objects and patched at its OXC span (mechanism:
//!   one `Machine::Run` call).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not validate `Kind` against the closed union `Dev | Build | Env`
//!   beyond the TypeScript alias it emits.
//! - Does not validate the TypeScript beyond `Codegen::Table::Validate`.
//!
//! Because: the define vocabulary is one authored table, so the build can
//! render the mirror without a human running a generator.

use std::path::Path;

use Syntactic::TypeScript::{Machine, Model::Value};

use crate::{
	Derive::Define::Project::Row,
	Runtime::Error::{Enum, Result::Type},
};

/// The single source of truth for the build-time define vocabulary.
const Source:&str = "Element/Common/Configuration/Source/Build/Define.rs";

/// The generated TypeScript mirror of the define vocabulary.
const Destination:&str = "Element/Wind/Source/Configuration/Defines.ts";

/// Tracks the TypeScript template so cargo rebuilds when it changes.
const _Template_Source:&str = include_str!("Defines.ts");

/// Compiled `Defines.ts` template (Rest, build time).
const Template:&str =
	Compile::Template!("Configuration/Source/Codegen/Sync/Defines.ts");

/// Render the build-time define mirror (table + resolver) as TypeScript.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the source cannot be read or parsed, the table
/// is empty, or the rendered TypeScript does not parse.
pub fn Fn(LandRoot:&Path) -> Type<super::Artefact> {
	let At = LandRoot.join(Source);

	let Text = super::Read::Fn(&At)?;

	let Rows = crate::Derive::Define::Extract::Fn(&Text, Source)
		.map_err(|Each| Enum::Manifest(Each.join("; ")))?;

	if Rows.is_empty() {
		return Err(Enum::Manifest(format!(
			"{}: no define rows found",
			At.display()
		)));
	}

	Ok(super::Artefact { Path:LandRoot.join(Destination), Text:Render(&Rows)? })
}

/// Render the build-time define mirror (table + resolver) as TypeScript.
fn Render(Rows:&[Row::Struct]) -> Type<String> {
	let mut Sorted:Vec<&Row::Struct> = Rows.iter().collect();

	Sorted.sort_by(|Left, Right| Left.Define.cmp(&Right.Define));

	let RowItems:Vec<Value> = Sorted
		.iter()
		.map(|Each| {
			Value::InlineObject(vec![
				("Define".to_string(), Value::String(Each.Define.clone())),
				("Env".to_string(), Value::String(Each.Env.clone())),
				("Default".to_string(), Value::String(Each.Default.clone())),
				("Kind".to_string(), Value::String(Each.Kind.clone())),
			])
		})
		.collect();

	let Patches:[(String, Value); 1] =
		[("DefineTable".to_string(), Value::Array_Inline(RowItems))];

	let Skeleton = Template.replace("__SOURCE__", Source);

	let Rendered = Machine::Run(&Skeleton, &Patches)
		.map_err(|Each| Enum::Manifest(format!("Defines: {Each}")))?;

	super::super::Table::Validate("Defines", &Rendered)
}
