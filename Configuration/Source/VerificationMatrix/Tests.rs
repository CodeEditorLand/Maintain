//! # VerificationMatrix::Tests: pure matrix and registry tests
//!
//! ## Contract
//!
//! - Pure unit tests: the declared matrix has no coverage finding; a row with
//!   no gate, test or probe fails with `InvariantWithoutCheck`; a probe with no
//!   negative control fails with `ProbeWithoutNegativeControl`; a probe with a
//!   negative control passes; every registered validator and packaged scenario
//!   is mapped; Markdown rendering is deterministic; gaps are typed and not
//!   claimed as covered rows.
//! - `MUST NOT` write to the repository or execute a packaged probe.

const NO_GATES:&[Gate_Reference] = &[];

const NO_TESTS:&[Test_Reference] = &[];

const NO_PROBES:&[Probe_Reference] = &[];

const NO_EVIDENCE:&[Evidence_Reference] = &[];

const NO_CONTROLS:&[Negative_Control] = &[];

fn Empty_Row(ID:&'static str) -> Row {
	Row {
		ID,

		Kind:Invariant_Kind::Contract_Invariant,

		Statement:"test invariant",

		Source:"test",

		Structural_Gates:NO_GATES,

		Unit_Tests:NO_TESTS,

		Vitest_Tests:NO_TESTS,

		Packaged_Probes:NO_PROBES,

		Evidence:NO_EVIDENCE,

		Negative_Controls:NO_CONTROLS,
	}
}

#[test]
fn Every_Declared_Row_Has_A_Check() {
	let Matrix = Evaluate::Derive(Registry::Rows(), Registry::Gaps());

	assert!(
		Matrix.Findings.is_empty(),
		"declared matrix findings: {:?}",
		Matrix.Findings
	);

	assert!(
		Matrix.Coverage.Total_Rows >= 40,
		"matrix rows: {}",
		Matrix.Coverage.Total_Rows
	);

	assert!(
		Matrix.Coverage.Rows_With_Structural_Gate > 0
			&& Matrix.Coverage.Rows_With_Unit_Test > 0
			&& Matrix.Coverage.Rows_With_Vitest_Test > 0
			&& Matrix.Coverage.Rows_With_Probe > 0,
		"matrix must cover every verification column: {}",
		Matrix.Coverage.Summary()
	);
}

#[test]
fn Uncovered_Row_Is_Rejected() {
	let Row = Empty_Row("test.uncovered");

	let Matrix = Evaluate::Derive(&[Row], &[]);

	assert_eq!(Matrix.Findings.len(), 1);

	assert_eq!(Matrix.Findings[0].Kind, Finding_Kind::Invariant_Without_Check);

	assert_eq!(Matrix.Findings[0].Row, "test.uncovered");
}

#[test]
fn Probe_Without_Negative_Control_Fails() {
	const EVIDENCE:&[Evidence_Reference] = &[Evidence_Reference {
		Schema:"land.verification.outcome/1",

		Path:"<Output stem>.outcomes.json",
	}];

	const PROBES:&[Probe_Reference] = &[Probe_Reference {
		Scenario:"runner-negative-control",

		Token:"expect",

		Evidence:EVIDENCE,

		Negative_Controls:NO_CONTROLS,
	}];

	let Row = Row {
		ID:"test.probe",

		Kind:Invariant_Kind::Contract_Invariant,

		Statement:"test probe",

		Source:"test",

		Structural_Gates:NO_GATES,

		Unit_Tests:NO_TESTS,

		Vitest_Tests:NO_TESTS,

		Packaged_Probes:PROBES,

		Evidence:NO_EVIDENCE,

		Negative_Controls:NO_CONTROLS,
	};

	let Matrix = Evaluate::Derive(&[Row], &[]);

	assert_eq!(Matrix.Findings.len(), 1);

	assert_eq!(
		Matrix.Findings[0].Kind,
		Finding_Kind::Probe_Without_Negative_Control
	);

	assert_eq!(Matrix.Coverage.Total_Probes, 1);

	assert_eq!(Matrix.Coverage.Probes_With_Negative_Control, 0);
}

#[test]
fn Probe_With_Negative_Control_Passes() {
	const CONTROLS:&[Negative_Control] = &[Negative_Control {
		Kind:super::Model::Control_Kind::Scenario,

		Reference:"runner-negative-control",
	}];

	const EVIDENCE:&[Evidence_Reference] = &[Evidence_Reference {
		Schema:"land.verification.outcome/1",

		Path:"<Output stem>.outcomes.json",
	}];

	const PROBES:&[Probe_Reference] = &[Probe_Reference {
		Scenario:"conformance-statusbar-prettier",

		Token:"status-item-once",

		Evidence:EVIDENCE,

		Negative_Controls:CONTROLS,
	}];

	let Row = Row {
		ID:"test.probe-with-control",

		Kind:Invariant_Kind::Contract_Invariant,

		Statement:"test probe with control",

		Source:"test",

		Structural_Gates:NO_GATES,

		Unit_Tests:NO_TESTS,

		Vitest_Tests:NO_TESTS,

		Packaged_Probes:PROBES,

		Evidence:NO_EVIDENCE,

		Negative_Controls:NO_CONTROLS,
	};

	let Matrix = Evaluate::Derive(&[Row], &[]);

	assert!(Matrix.Findings.is_empty(), "{:?}", Matrix.Findings);

	assert_eq!(Matrix.Coverage.Total_Probes, 1);

	assert_eq!(Matrix.Coverage.Probes_With_Negative_Control, 1);

	assert_eq!(Matrix.Coverage.Rows_With_Negative_Control, 1);
}

#[test]
fn Registry_Maps_Every_Registered_Validator() {
	let Mapped:BTreeSet<&str> = Registry::Rows()
		.iter()
		.flat_map(|Row| Row.Structural_Gates.iter())
		.filter(|Gate| Gate.Kind == Gate_Kind::Validator)
		.map(|Gate| Gate.Name)
		.collect();

	for Validator in crate::Registry::Validators() {
		assert!(
			Mapped.contains(Validator.Name),
			"registered validator `{}` is not mapped by the verification matrix",
			Validator.Name
		);
	}

	assert!(
		Mapped.contains("verification-matrix"),
		"the matrix validator must map itself"
	);
}

#[test]
fn Registry_Maps_Every_Packaged_Scenario() {
	let Probed:BTreeSet<&str> = Registry::Rows()
		.iter()
		.flat_map(|Row| Row.Packaged_Probes.iter())
		.map(|Probe| Probe.Scenario)
		.collect();

	for ID in crate::Test::Scenario::Builtin::Identifiers() {
		if ID == "runner-selftest" || ID == "runner-negative-control" {
			continue;
		}

		assert!(
			Probed.contains(ID),
			"built-in scenario `{ID}` is not mapped as a packaged probe"
		);
	}

	let Has_Negative_Control = Registry::Rows()
		.iter()
		.flat_map(|Row| Row.Packaged_Probes.iter())
		.flat_map(|Probe| Probe.Negative_Controls.iter())
		.any(|Control| Control.Reference == "runner-negative-control");

	assert!(Has_Negative_Control, "runner-negative-control must be referenced");
}

#[test]
fn Every_Probe_Names_A_Negative_Control() {
	let Matrix = Evaluate::Derive(Registry::Rows(), Registry::Gaps());

	assert_eq!(
		Matrix.Coverage.Total_Probes,
		Matrix.Coverage.Probes_With_Negative_Control,
		"every packaged probe must name a negative control: {}",
		Matrix.Coverage.Summary()
	);

	assert!(Matrix.Coverage.Total_Probes > 0);
}

/// Synthetic open gap so the typing invariant stays exercised while the
/// registry itself has no missing-check gaps.
const SYNTHETIC_GAP:Gap = Gap {
	ID:"bugclass.synthetic-gap",

	Statement:"synthetic gap for the typing invariant",

	Module:"Element/Maintain/Configuration/Source/VerificationMatrix/Tests.rs",

	Reason:"synthetic gap proves the typing invariant without an open registry gap",
};

fn Collect_Gap_Violations(Rows:&[Row], Gaps:&[Gap]) -> Vec<String> {
	let Row_IDs:BTreeSet<&str> = Rows.iter().map(|Row| Row.ID).collect();

	let mut Violations:Vec<String> = Vec::new();

	for Gap in Gaps {
		if !Gap.ID.starts_with("bugclass.") {
			Violations
				.push(format!("gap id is not typed as bugclass: {}", Gap.ID));
		}

		if Gap.Reason.is_empty() {
			Violations.push(format!("gap has an empty reason: {}", Gap.ID));
		}

		if Row_IDs.contains(Gap.ID) {
			Violations.push(format!(
				"gap `{}` is claimed as a covered matrix row",
				Gap.ID
			));
		}
	}

	Violations
}

#[test]
fn Gaps_Are_Typed_And_Not_Claimed_As_Rows() {
	assert_eq!(
		Collect_Gap_Violations(Registry::Rows(), Registry::Gaps()),
		Vec::<String>::new(),
		"registered gaps must be typed and unclaimed"
	);

	const SYNTHETIC_GAPS:&[Gap] = &[SYNTHETIC_GAP];

	assert_eq!(
		Collect_Gap_Violations(Registry::Rows(), SYNTHETIC_GAPS),
		Vec::<String>::new(),
		"the synthetic gap must be typed and unclaimed"
	);

	let Claiming = [Empty_Row("bugclass.synthetic-gap")];

	assert_eq!(
		Collect_Gap_Violations(&Claiming, SYNTHETIC_GAPS),
		vec![String::from(
			"gap `bugclass.synthetic-gap` is claimed as a covered matrix row"
		)],
		"a row claiming a gap id must be reported"
	);

	const UNTYPED:&[Gap] = &[Gap {
		ID:"synthetic-gap",

		Statement:"untyped synthetic gap",

		Module:"",

		Reason:"",
	}];

	assert_eq!(
		Collect_Gap_Violations(Registry::Rows(), UNTYPED),
		vec![
			String::from("gap id is not typed as bugclass: synthetic-gap"),
			String::from("gap has an empty reason: synthetic-gap"),
		],
		"an untyped gap with an empty reason must be reported"
	);

	let Matrix = Evaluate::Derive(Registry::Rows(), SYNTHETIC_GAPS);

	assert_eq!(Matrix.Gaps, SYNTHETIC_GAPS);

	let Markdown = Render::Markdown(&Matrix);

	assert!(
		Markdown.contains(
			"- `bugclass.synthetic-gap`: synthetic gap for the typing invariant (module: Element/Maintain/Configuration/Source/VerificationMatrix/Tests.rs; reason: synthetic gap proves the typing invariant without an open registry gap)"
		),
		"non-empty gaps must render: {Markdown}"
	);
}

#[test]
fn Render_Markdown_Is_Deterministic() {
	let Matrix = Evaluate::Derive(Registry::Rows(), Registry::Gaps());

	let First = Render::Markdown(&Matrix);

	let Second = Render::Markdown(&Matrix);

	assert_eq!(First, Second);

	assert!(First.contains("# Land Verification Matrix"));

	assert!(First.contains("| ownership.artifact-producer |"));

	assert!(First.contains("## Missing-Check Gaps"));

	assert!(First.contains("bugclass.generated-doc-links"));

	let Empty = Evaluate::Derive(&[], &[]);

	assert!(
		Render::Markdown(&Empty)
			.ends_with("## Missing-Check Gaps\n\nNone.\n"),
		"empty gaps must render as None."
	);
}

#[test]
fn Render_JSON_Carries_The_Schema_And_Coverage() {
	let Matrix = Evaluate::Derive(Registry::Rows(), Registry::Gaps());

	let Text = Render::JSON(&Matrix).expect("matrix JSON");

	assert!(Text.contains("\"Schema\": \"Land.VerificationMatrix/1\""));

	assert!(Text.contains("\"Total_Rows\":"));

	assert!(Text.ends_with('\n'));
}

use std::collections::BTreeSet;

use super::{
	Evaluate,
	Model::{
		Evidence_Reference,
		Finding_Kind,
		Gap,
		Gate_Kind,
		Gate_Reference,
		Invariant_Kind,
		Negative_Control,
		Probe_Reference,
		Row,
		Test_Reference,
	},
	Registry,
	Render,
};
