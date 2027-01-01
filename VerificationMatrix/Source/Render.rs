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

fn Gate_Text(Gates: &[Gate_Reference]) -> String {

	if Gates.is_empty() {
		return String::from("-");
	}

	let mut Out = String::new();

	for (Index, Each) in Gates.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		let _ = write!(Out, "{}:{}", Each.Kind.Label(), Each.Name);
	}

	Out
}

fn Test_Text(Tests: &[Test_Reference]) -> String {

	if Tests.is_empty() {
		return String::from("-");
	}

	let mut Out = String::new();

	for (Index, Each) in Tests.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		let _ = write!(Out, "{}#{}", Each.Path, Each.Name);
	}

	Out
}

fn Probe_Text(Probes: &[Probe_Reference]) -> String {

	if Probes.is_empty() {
		return String::from("-");
	}

	let mut Out = String::new();

	for (Index, Each) in Probes.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		let _ = write!(Out, "{} ({})", Each.Scenario, Each.Token);
	}

	Out
}

fn Control_Text(Controls: &[Negative_Control]) -> String {

	if Controls.is_empty() {
		return String::from("-");
	}

	let mut Out = String::new();

	for (Index, Each) in Controls.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		let _ = write!(Out, "{}:{}", Each.Kind.Label(), Each.Reference);
	}

	Out
}

fn Evidence_Text(Row: &Row) -> String {

	let mut Out = String::new();

	for Each in Row.Evidence {
		if !Out.is_empty() {
			Out.push_str(", ");
		}

		let _ = write!(Out, "{}@{}", Each.Schema, Each.Path);
	}

	for Probe in Row.Packaged_Probes {
		for Each in Probe.Evidence {
			if !Out.is_empty() {
				Out.push_str(", ");
			}

			let _ = write!(Out, "{}@{}", Each.Schema, Each.Path);
		}
	}

	if Out.is_empty() {
		return String::from("-");
	}

	Out
}

/// Render the matrix as one deterministic Markdown document.
pub fn Markdown(Matrix: &Matrix) -> String {

	let mut Out = String::new();

	Out.push_str("# Land Verification Matrix\n\n");

	let _ = write!(Out, "Schema: `{}`\n\n", Matrix.Schema);

	let _ = write!(Out, "Coverage: {}\n\n", Matrix.Coverage.Summary());

	Out.push_str("| ID | Kind | Structural gate | Unit test | Vitest test | Packaged probe | Evidence | Negative control |\n");

	Out.push_str("| --- | --- | --- | --- | --- | --- | --- | --- |\n");

	for Row in &Matrix.Rows {
		let _ = write!(
			Out,

			"| {} | {} | {} | {} | {} | {} | {} | {} |\n",

			Row.ID,

			Row.Kind.Label(),

			Gate_Text(Row.Structural_Gates),

			Test_Text(Row.Unit_Tests),

			Test_Text(Row.Vitest_Tests),

			Probe_Text(Row.Packaged_Probes),

			Evidence_Text(Row),

			Control_Text(Row.Negative_Controls),
		);
	}

	Out.push_str("\n## Findings\n\n");

	if Matrix.Findings.is_empty() {
		Out.push_str("None.\n");
	} else {
		for Finding in &Matrix.Findings {
			let _ = write!(
				Out,

				"- `{}` ({}) {}\n",

				Finding.Row,

				Finding.Kind.Label(),

				Finding.Detail
			);
		}
	}

	Out.push_str("\n## Missing-Check Gaps\n\n");

	if Matrix.Gaps.is_empty() {
		Out.push_str("None.\n");
	} else {
		for Gap in Matrix.Gaps {
			let _ = write!(
				Out,

				"- `{}`: {} (module: {}; reason: {})\n",

				Gap.ID,

				Gap.Statement,

				match Gap.Module.is_empty() {
					true => "-",

					false => Gap.Module,
				},

				Gap.Reason
			);
		}
	}

	Out
}

/// Render the matrix as pretty JSON with a trailing newline.
pub fn JSON(Matrix: &Matrix) -> Result<String, String> {

	let mut Text = serde_json::to_string_pretty(Matrix)
		.map_err(|Error| format!("verification matrix JSON: {Error}"))?;

	Text.push('\n');

	Ok(Text)
}

use std::fmt::Write as _;

use super::Model::{
	Gate_Reference,
	Matrix,
	Negative_Control,
	Probe_Reference,
	Row,
	Test_Reference,
};
