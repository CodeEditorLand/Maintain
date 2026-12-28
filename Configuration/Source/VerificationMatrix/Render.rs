//! # VerificationMatrix::Render: deterministic matrix projections
//!
//! ## Contract
//!
//! - `Markdown(&Matrix) -> String`: one deterministic Markdown document with
//!   the coverage summary, every row (id, kind, structural gate, unit test,
//!   vitest test, packaged probe, evidence, negative control) and the
//!   missing-check gaps.
//! - `JSON(&Matrix) -> Result<String, String>`: pretty JSON of the typed matrix
//!   with a trailing newline.
//! - `MUST` preserve registry row order and never read files or the clock.
//!
//! ## Limits
//!
//! - Report rendering only; the matrix gate owns reference checking.

fn Gate_Text(Gates:&[Gate_Reference]) -> String {

	if Gates.is_empty() {
		return String::from("-");
	}

	Gates
		.iter()
		.map(|Each| format!("{}:{}", Each.Kind.Label(), Each.Name))
		.collect::<Vec<String>>()
		.join(", ")
}

fn Test_Text(Tests:&[Test_Reference]) -> String {

	if Tests.is_empty() {
		return String::from("-");
	}

	Tests
		.iter()
		.map(|Each| format!("{}#{}", Each.Path, Each.Name))
		.collect::<Vec<String>>()
		.join(", ")
}

fn Probe_Text(Probes:&[Probe_Reference]) -> String {

	if Probes.is_empty() {
		return String::from("-");
	}

	Probes
		.iter()
		.map(|Each| format!("{} ({})", Each.Scenario, Each.Token))
		.collect::<Vec<String>>()
		.join(", ")
}

fn Control_Text(Controls:&[Negative_Control]) -> String {

	if Controls.is_empty() {
		return String::from("-");
	}

	Controls
		.iter()
		.map(|Each| format!("{}:{}", Each.Kind.Label(), Each.Reference))
		.collect::<Vec<String>>()
		.join(", ")
}

fn Evidence_Text(Row:&Row) -> String {

	let mut Parts:Vec<String> = Row
		.Evidence
		.iter()
		.map(|Each| format!("{}@{}", Each.Schema, Each.Path))
		.collect();

	for Probe in Row.Packaged_Probes {
		for Each in Probe.Evidence {
			Parts.push(format!("{}@{}", Each.Schema, Each.Path));
		}
	}

	if Parts.is_empty() {
		return String::from("-");
	}

	Parts.join(", ")
}

/// Render the matrix as one deterministic Markdown document.
pub fn Markdown(Matrix:&Matrix) -> String {

	let mut Out = String::new();

	Out.push_str("# Land Verification Matrix\n\n");

	Out.push_str(&format!("Schema: `{}`\n\n", Matrix.Schema));

	Out.push_str(&format!("Coverage: {}\n\n", Matrix.Coverage.Summary()));

	Out.push_str("| ID | Kind | Structural gate | Unit test | Vitest test | Packaged probe | Evidence | Negative control |\n");

	Out.push_str("| --- | --- | --- | --- | --- | --- | --- | --- |\n");

	for Row in &Matrix.Rows {
		Out.push_str(&format!(
			"| {} | {} | {} | {} | {} | {} | {} | {} |\n",

			Row.ID,

			Row.Kind.Label(),

			Gate_Text(Row.Structural_Gates),

			Test_Text(Row.Unit_Tests),

			Test_Text(Row.Vitest_Tests),

			Probe_Text(Row.Packaged_Probes),

			Evidence_Text(Row),

			Control_Text(Row.Negative_Controls),
		));
	}

	Out.push_str("\n## Findings\n\n");

	if Matrix.Findings.is_empty() {
		Out.push_str("None.\n");
	} else {
		for Finding in &Matrix.Findings {
			Out.push_str(&format!(
				"- `{}` ({}) {}\n",

				Finding.Row,

				Finding.Kind.Label(),

				Finding.Detail
			));
		}
	}

	Out.push_str("\n## Missing-Check Gaps\n\n");

	if Matrix.Gaps.is_empty() {
		Out.push_str("None.\n");
	} else {
		for Gap in Matrix.Gaps {
			Out.push_str(&format!(
				"- `{}`: {} (module: {}; reason: {})\n",

				Gap.ID,

				Gap.Statement,

				match Gap.Module.is_empty() {
					true => "-",

					false => Gap.Module,
				},

				Gap.Reason
			));
		}
	}

	Out
}

/// Render the matrix as pretty JSON with a trailing newline.
pub fn JSON(Matrix:&Matrix) -> Result<String, String> {

	let mut Text = serde_json::to_string_pretty(Matrix)
		.map_err(|Error| format!("verification matrix JSON: {Error}"))?;

	Text.push('\n');

	Ok(Text)
}

use super::Model::{
	Gate_Reference,
	Matrix,
	Negative_Control,
	Probe_Reference,
	Row,
	Test_Reference,
};
