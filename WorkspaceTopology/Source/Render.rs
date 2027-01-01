//! # WorkspaceTopology::Render: deterministic manifest-section text of the workspace topology
//!
//! ## Contract
//!
//! - `Exports_Value` / `Paths_Value`: the parsed `serde_json` values used by
//!   the drift check and the manifest splices.
//! - `Exports_Text` / `Paths_Text`: tab-indented JSON value text spliced into
//!   the owned `package.json` `exports` and `tsconfig*.json`
//!   `compilerOptions.paths` members.
//! - `Alias_Block`: the generated interior of a source-alias block between the
//!   `Contract::Alias_Begin` / `Contract::Alias_End` lines.
//!
//! ## Limits
//!
//! - Pure rendering; no file reads or writes. External manifest entries are
//!   never rendered: they stay authored and byte-identical in the manifest.

/// Build the parsed `exports` value of one package from its projected rules.
pub fn Exports_Value(
	Rules: &[&super::Model::Export_Rule],
) -> serde_json::Value {

	let mut Object = serde_json::Map::new();

	for Rule in Rules {
		let Value = if Rule.Types.is_empty() {
			serde_json::Value::String(Rule.Default.clone())
		} else {
			let mut Conditions = serde_json::Map::new();

			Conditions.insert(
				String::from("types"),

				serde_json::Value::String(Rule.Types.clone()),
			);

			Conditions.insert(
				String::from("default"),

				serde_json::Value::String(Rule.Default.clone()),
			);

			serde_json::Value::Object(Conditions)
		};

		Object.insert(Rule.Subpath.clone(), Value);
	}

	serde_json::Value::Object(Object)
}

/// Build the parsed `compilerOptions.paths` value from projected pairs.
pub fn Paths_Value(Pairs: &[(&str, &str)]) -> serde_json::Value {

	let mut Object = serde_json::Map::new();

	for (Specifier, Target) in Pairs {
		Object.insert(
			(*Specifier).to_string(),

			serde_json::Value::Array(vec![serde_json::Value::String(
				(*Target).to_string(),
			)]),
		);
	}

	serde_json::Value::Object(Object)
}

/// Render the `exports` member value text at the given base indentation.
pub fn Exports_Text(
	Rules: &[&super::Model::Export_Rule],

	Base_Indent: usize,
) -> Result<String, String> {

	let Outer = "\t".repeat(Base_Indent);

	let Inner = "\t".repeat(Base_Indent + 1);

	let Deep = "\t".repeat(Base_Indent + 2);

	let mut Out = String::from("{\n");

	for (Index, Rule) in Rules.iter().enumerate() {
		let Comma = if Index + 1 < Rules.len() { "," } else { "" };

		if Rule.Types.is_empty() {
			let _ = write!(
				Out,

				"{Inner}{}: {}{Comma}\n",

				JSON_Quote(&Rule.Subpath)?,

				JSON_Quote(&Rule.Default)?
			);
		} else {
			let _ = write!(
				Out,

				"{Inner}{}: {{\n{Deep}\"types\": {},\n{Deep}\"default\": {}\n{Inner}}}{Comma}\n",

				JSON_Quote(&Rule.Subpath)?,

				JSON_Quote(&Rule.Types)?,

				JSON_Quote(&Rule.Default)?
			);
		}
	}

	Out.push_str(&Outer);

	Out.push('}');

	Ok(Out)
}

/// Render the `compilerOptions.paths` member value text at the given base
/// indentation.
pub fn Paths_Text(
	Pairs: &[(&str, &str)],

	Base_Indent: usize,
) -> Result<String, String> {

	let Outer = "\t".repeat(Base_Indent);

	let Inner = "\t".repeat(Base_Indent + 1);

	let mut Out = String::from("{\n");

	for (Index, (Specifier, Target)) in Pairs.iter().enumerate() {
		let Comma = if Index + 1 < Pairs.len() { "," } else { "" };

		let _ = write!(
			Out,

			"{Inner}{}: [{}]{Comma}\n",

			JSON_Quote(Specifier)?,

			JSON_Quote(Target)?
		);
	}

	Out.push_str(&Outer);

	Out.push('}');

	Ok(Out)
}

/// Render the interior of one source-alias block.
pub fn Alias_Block(
	Rows: &[&super::Model::Source_Alias],
) -> Result<String, String> {

	let mut Out = String::new();

	for Row in Rows {
		let Indent = Row.Indent.as_str();

		let Specifier = JSON_Quote(&Row.Specifier)?;

		let Relative = JSON_Quote(&Row.Relative)?;

		let _ = write!(
			Out,

			"{Indent}{Specifier}: fileURLToPath(\n{Indent}\tnew URL({Relative}, import.meta.url),\n{Indent}),\n"
		);
	}

	Ok(Out)
}

/// Quote one string as a JSON/TypeScript string literal.
pub fn JSON_Quote(Text: &str) -> Result<String, String> {

	serde_json::to_string(Text)
		.map_err(|Why| format!("workspace topology render: {Why}"))
}

use std::fmt::Write as _;
