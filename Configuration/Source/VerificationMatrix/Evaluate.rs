//! # VerificationMatrix::Evaluate: pure matrix projection and coverage findings
//!
//! ## Contract
//!
//! - `Derive(Rows, Gaps) -> Matrix`: counts rows by kind and by verification
//!   column, and emits one `InvariantWithoutCheck` finding for every row with
//!   no structural gate, unit test, vitest test or packaged probe, one
//!   `ProbeWithoutNegativeControl` finding for every probe with no negative
//!   control, and one `DuplicateRowID` finding for every repeated row id.
//! - `MUST` never treat a missing column as a pass: an empty row fails.
//! - `MUST` stay pure: it reads only its arguments and never touches a file,
//!   socket or process.
//!
//! ## Limits
//!
//! - Pure coverage only; reference existence against the tree is owned by
//!   `VerificationMatrix::Gate`.

/// Derive the typed matrix, coverage counts and coverage findings.
pub fn Derive(Rows:&[Row], Gaps:&'static [Gap]) -> Matrix {

	let mut Findings:Vec<Finding> = Vec::new();

	let mut Coverage = Coverage::default();

	let mut Seen:BTreeSet<&'static str> = BTreeSet::new();

	for Row in Rows {
		Coverage.Total_Rows += 1;

		match Row.Kind {
			Invariant_Kind::Ownership_Invariant => {
				Coverage.Ownership_Invariants += 1;
			},

			Invariant_Kind::Contract_Invariant => {
				Coverage.Contract_Invariants += 1;
			},

			Invariant_Kind::Bug_Class_Rule => {
				Coverage.Bug_Class_Rules += 1;
			},
		}

		if !Seen.insert(Row.ID) {
			Findings.push(Finding {
				Kind:Finding_Kind::Duplicate_Row_ID,
				Row:Row.ID.to_string(),
				Detail:format!("duplicate matrix row id `{}`", Row.ID),
			});
		}

		let Has_Gate = !Row.Structural_Gates.is_empty();

		let Has_Unit_Test = !Row.Unit_Tests.is_empty();

		let Has_Vitest_Test = !Row.Vitest_Tests.is_empty();

		let Has_Probe = !Row.Packaged_Probes.is_empty();

		if Has_Gate {
			Coverage.Rows_With_Structural_Gate += 1;
		}

		if Has_Unit_Test {
			Coverage.Rows_With_Unit_Test += 1;
		}

		if Has_Vitest_Test {
			Coverage.Rows_With_Vitest_Test += 1;
		}

		if Has_Probe {
			Coverage.Rows_With_Probe += 1;
		}

		Coverage.Total_Structural_Gates += Row.Structural_Gates.len();

		Coverage.Total_Unit_Tests += Row.Unit_Tests.len();

		Coverage.Total_Vitest_Tests += Row.Vitest_Tests.len();

		Coverage.Total_Evidence += Row.Evidence.len();

		Coverage.Total_Negative_Controls += Row.Negative_Controls.len();

		let Has_Evidence = !Row.Evidence.is_empty()

			|| Row
				.Packaged_Probes
				.iter()
				.any(|Probe| !Probe.Evidence.is_empty());

		if Has_Evidence {
			Coverage.Rows_With_Evidence += 1;
		}

		let mut Probe_With_Control = false;

		for Probe in Row.Packaged_Probes {
			Coverage.Total_Probes += 1;

			Coverage.Total_Evidence += Probe.Evidence.len();

			Coverage.Total_Negative_Controls += Probe.Negative_Controls.len();

			if Probe.Negative_Controls.is_empty() {
				Findings.push(Finding {
					Kind:Finding_Kind::Probe_Without_Negative_Control,
					Row:Row.ID.to_string(),
					Detail:format!(
						"probe `{}` on row `{}` has no negative control",

						Probe.Scenario, Row.ID
					),
				});
			} else {
				Coverage.Probes_With_Negative_Control += 1;

				Probe_With_Control = true;
			}
		}

		if !Row.Negative_Controls.is_empty() || Probe_With_Control {
			Coverage.Rows_With_Negative_Control += 1;
		}

		if !Has_Gate && !Has_Unit_Test && !Has_Vitest_Test && !Has_Probe {
			Findings.push(Finding {
				Kind:Finding_Kind::Invariant_Without_Check,
				Row:Row.ID.to_string(),
				Detail:format!(
					"invariant `{}` has no structural gate, unit test, vitest test or packaged probe",

					Row.ID
				),
			});
		}
	}

	Matrix { Schema, Rows:Rows.to_vec(), Coverage, Findings, Gaps }
}

use std::collections::BTreeSet;

use super::Model::{
	Coverage,
	Finding,
	Finding_Kind,
	Gap,
	Invariant_Kind,
	Matrix,
	Row,
	Schema,
};
