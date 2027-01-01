//! # Template::TsconfigCheck::Text: substitute the variables into the shared source
//!
//! ## Contract
//!
//! - `Fn(Name, Model) -> Result<String, String>`: fills the shared
//!   `Source.json.template` through `Hosted::Template::Substitute::Fn` (one
//!   deterministic pass, unknown or malformed placeholders refused) with
//!   `Hosted::Template::Escape::Fn` JSON-body escaping for `RootDir`, then
//!   validates the result as JSON and renders it through Topcoat.
//! - `MUST` emit byte-identical output to the previous sequential `.replace`
//!   implementation for every model.

/// Substitute the variables into the shared source.
///
/// # Errors
///
/// Returns an error when the substituted JSON does not parse.
pub fn Fn(Name:&str, Model:&Model) -> Result<String, String> {

	let Quote = |Value:&str| {
		serde_json::to_string(Value)
			.map_err(|Cause| format!("TsconfigCheck/{Name}: {Cause}"))
	};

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
			let mut Values:Vec<String> = Vec::new();

			for Each in Types {
				Values.push(Quote(*Each)?);
			}

			format!(",\n\t\t\"types\": [{}]", Values.join(", "))
		},

		(None, Some(Roots)) => {
			let mut Values:Vec<String> = Vec::new();

			for Each in Roots {
				Values.push(format!("\t\t\t{}", Quote(*Each)?));
			}

			format!(",\n\t\t\"typeRoots\": [\n{}\n\t\t]", Values.join(",\n"))
		},

		(None, None) => String::new(),
	};

	let mut Include:Vec<String> = Vec::new();

	for Each in Model.Include {
		Include.push(Quote(*Each)?);
	}

	let RootDir = Hosted::Template::Escape::Fn(
		&Hosted::Template::Mode::TemplateModeEnum::JSON,

		Model.RootDir,
	);

	let IncludeText = format!("[{}]", Include.join(", "));

	let Rendered = Hosted::Template::Substitute::Fn(
		Source,

		&[
			("DeclarationBlock", Declaration.as_str()),

			("EmitDeclarationOnlyBlock", EmitDeclarationOnly.as_str()),

			("RootDir", RootDir.as_str()),

			("TypeBlock", TypeBlock.as_str()),

			("Include", IncludeText.as_str()),
		],
	)
	.map_err(|Cause| format!("TsconfigCheck/{Name}: {Cause}"))?;

	serde_json::from_str::<serde_json::Value>(&Rendered)
		.map_err(|Cause| format!("TsconfigCheck/{Name}: {Cause}"))?;

	super::super::Render::Fn(super::Template::Fn(Rendered))
}

use super::{Model::TsconfigCheckModelRow as Model, Source::Const as Source};
