//! # Template::TsconfigCheck: the one Topcoat view for every `tsconfig.check.json`
//!
//! ## Contract
//!
//! - `MUST` read the shared JSON source from
//!   `TsconfigCheck/Source.json.template` through `include_str!`; this module
//!   only substitutes the per-Element variables, validates the JSON and renders
//!   (mechanism: `include_str!` + `serde_json`).
//! - `Model`: the variables one Element contributes: `RootDir`, `Include`,
//!   `Declaration`, `EmitDeclarationOnly`, `Types` and `TypeRoots`.
//! - `Text(<Name>, <Model>) -> Result<String, String>`: substitutes the
//!   variables into the shared source, parses the result with `serde_json` and
//!   renders it through `Template::Render::Fn`.
//! - `Write(<LandRoot>, <DryRun>) -> Result<bool, String>`: projects the
//!   rendered config onto every existing
//!   `<LandRoot>/Element/<Name>/tsconfig.check.json` that has a `Model`.
//! - `MUST NOT` embed the JSON layout in this file: the source lives in
//!   `TsconfigCheck/Source.json` (mechanism: `include_str!` only).
//!
//! ## Limits
//!
//! - Only the five Elements with a `tsconfig.check.json` model are projected.
//! - Normalizes key order and formatting to the shared source; per-Element
//!   decisions are limited to the `Model` fields.

use std::path::Path;

use topcoat::{
	context::Cx,
	view::{Unescaped, View, view},
};

/// The shared `tsconfig.check.json` source.
const Source:&str = include_str!("TsconfigCheck/Source.json.template");

/// The per-Element decisions substituted into the shared source.
pub struct Model {

	/// The `compilerOptions.rootDir` value.
	pub RootDir:&'static str,

	/// The `include` array values.
	pub Include:&'static [&'static str],

	/// Whether the declaration fields are present.
	pub Declaration:Option<bool>,

	/// Whether `emitDeclarationOnly` is present.
	pub EmitDeclarationOnly:Option<bool>,

	/// The optional `types` array.
	pub Types:Option<&'static [&'static str]>,

	/// The optional `typeRoots` array.
	pub TypeRoots:Option<&'static [&'static str]>,
}

/// The decision table keyed by Element directory name.
fn Models() -> Vec<(&'static str, Model)> {

	vec![
		(
			"Cocoon",

			Model {
				RootDir:".",

				Include:&["Source"],

				Declaration:Some(false),

				EmitDeclarationOnly:Some(false),

				Types:Some(&["node"]),

				TypeRoots:None,
			},
		),

		(
			"Common",

			Model {
				RootDir:".",

				Include:&["TypeScript"],

				Declaration:Some(false),

				EmitDeclarationOnly:Some(false),

				Types:None,

				TypeRoots:None,
			},
		),

		(
			"Sky",

			Model {
				RootDir:".",

				Include:&["Source", "Configuration/Override"],

				Declaration:None,

				EmitDeclarationOnly:None,

				Types:None,

				TypeRoots:Some(&[
					"./node_modules/@types",

					"./node_modules",

					"../../node_modules/@types",

					"../../node_modules",
				]),
			},
		),

		(
			"Wind",

			Model {
				RootDir:"..",

				Include:&[
					"Source",
					"Configuration/Generated",
					"Configuration/Override",
				],

				Declaration:None,

				EmitDeclarationOnly:Some(false),

				Types:None,

				TypeRoots:None,
			},
		),

		(
			"Worker",

			Model {
				RootDir:".",

				Include:&["Source"],

				Declaration:Some(false),

				EmitDeclarationOnly:Some(false),

				Types:None,

				TypeRoots:None,
			},
		),
	]
}

/// Render the substituted config through Topcoat.
pub fn Template(Text:String) -> impl View + use<> {

	let cx = Cx::new();

	view! {
		(Unescaped::new_unchecked(Text))
	}
}

/// Substitute the variables into the shared source.
///
/// # Errors
///
/// Returns an error when the substituted JSON does not parse.
pub fn Text(Name:&str, Model:&Model) -> Result<String, String> {

	let Declaration = match Model.Declaration {
		Some(Value) => {
			format!(
				"\t\t\"declaration\": {Value},\n\t\t\"declarationMap\": {Value},\n"
			)
		},

		None => String::new(),
	};

	let EmitDeclarationOnly = match Model.EmitDeclarationOnly {
		Some(Value) => format!("\t\t\"emitDeclarationOnly\": {Value},\n"),

		None => String::new(),
	};

	let TypeBlock = match (Model.Types, Model.TypeRoots) {
		(Some(Types), _) => {
			let Values:Vec<String> =
				Types.iter().map(|Each| format!("\"{Each}\"")).collect();

			format!(",\n\t\t\"types\": [{}]", Values.join(", "))
		},

		(None, Some(Roots)) => {
			let Values:Vec<String> =
				Roots.iter().map(|Each| format!("\t\t\t\"{Each}\"")).collect();

			format!(",\n\t\t\"typeRoots\": [\n{}\n\t\t]", Values.join(",\n"))
		},

		(None, None) => String::new(),
	};

	let Include:Vec<String> =
		Model.Include.iter().map(|Each| format!("\"{Each}\"")).collect();

	let Rendered = Source
		.replace("{{DeclarationBlock}}", &Declaration)
		.replace("{{EmitDeclarationOnlyBlock}}", &EmitDeclarationOnly)
		.replace("{{RootDir}}", Model.RootDir)
		.replace("{{TypeBlock}}", &TypeBlock)
		.replace("{{Include}}", &format!("[{}]", Include.join(", ")));

	serde_json::from_str::<serde_json::Value>(&Rendered)
		.map_err(|Cause| format!("TsconfigCheck/{Name}: {Cause}"))?;

	super::Render::Fn(Template(Rendered))
}

/// Project the config onto every existing Element `tsconfig.check.json` with a
/// model.
///
/// # Errors
///
/// Returns an error when rendering, reading or writing fails.
pub fn Write(LandRoot:&Path, DryRun:bool) -> Result<bool, String> {

	let Models = Models();

	let mut Changed = false;

	for Entry in Hosted::Walk::Entries::Fn(&LandRoot.join("Element")) {
		let Some(Name) = Entry.file_name().and_then(|Each| Each.to_str())

		else {
			continue;
		};

		let Target = Entry.join("tsconfig.check.json");

		if !Target.is_file() {
			continue;
		}

		let Some((_, Model)) = Models.iter().find(|(Key, _)| *Key == Name)

		else {
			continue;
		};

		let Existing = std::fs::read_to_string(&Target)
			.map_err(|Cause| format!("{}: {Cause}", Target.display()))?;

		let Text = Text(Name, Model)?;

		if Existing == Text {
			continue;
		}

		Changed = true;

		if DryRun {
			continue;
		}

		Hosted::File::WriteChanged::Fn(&Target, &Text)
			.map_err(|Each| format!("{}: {Each}", Target.display()))?;
	}

	Ok(Changed)
}
