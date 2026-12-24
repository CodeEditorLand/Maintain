//! # Template::TsconfigCheck::Text: substitute the variables into the shared source

use super::Model::Struct as Model;
use super::Source::Const as Source;

/// Substitute the variables into the shared source.
///
/// # Errors
///
/// Returns an error when the substituted JSON does not parse.
pub fn Fn(Name:&str, Model:&Model) -> Result<String, String> {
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

	super::super::Render::Fn(super::Template::Fn(Rendered))
}
