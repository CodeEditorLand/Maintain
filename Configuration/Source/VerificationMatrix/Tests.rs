//! # VerificationMatrix::Tests: pure matrix and registry tests
//!
//! ## Contract
//!
//! - Pure unit tests: a row with no gate, test or probe fails with
//!   `InvariantWithoutCheck`; a probe with no negative control fails with
//!   `ProbeWithoutNegativeControl`; a probe with a negative control passes;
//!   Markdown rendering is deterministic; gaps are typed and not claimed as
//!   covered rows. Live-tree coverage (declared rows, every registered
//!   validator, every packaged scenario) is proved by
//!   `VerificationMatrix::Gate::Check` inside `Gate::Fn`.
//! - `MUST NOT` write to the repository or execute a packaged probe.

const NO_GATES: &[Gate_Reference] = &[];

const NO_TESTS: &[Test_Reference] = &[];

const NO_EVIDENCE: &[Evidence_Reference] = &[];

const NO_CONTROLS: &[Negative_Control] = &[];

fn Empty_Row(ID: &'static str) -> Row {
	Row {
		ID,

		Kind: Invariant_Kind::Contract_Invariant,

		Statement: "test invariant",

		Source: "test",

		Structural_Gates: NO_GATES,

		Unit_Tests: NO_TESTS,

		Vitest_Tests: NO_TESTS,

		Packaged_Probes: {
			let Eliminated: &[Probe_Reference] = &[];

			Eliminated
		},

		Evidence: NO_EVIDENCE,

		Negative_Controls: NO_CONTROLS,
	}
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
	const EVIDENCE: &[Evidence_Reference] = &[Evidence_Reference {
		Schema: "land.verification.outcome/1",

		Path: "<Output stem>.outcomes.json",
	}];

	const PROBES: &[Probe_Reference] = &[Probe_Reference {
		Scenario: "runner-negative-control",

		Token: "expect",

		Evidence: EVIDENCE,

		Negative_Controls: NO_CONTROLS,
	}];

	let Row = Row {
		ID: "test.probe",

		Kind: Invariant_Kind::Contract_Invariant,

		Statement: "test probe",

		Source: "test",

		Structural_Gates: NO_GATES,

		Unit_Tests: NO_TESTS,

		Vitest_Tests: NO_TESTS,

		Packaged_Probes: PROBES,

		Evidence: NO_EVIDENCE,

		Negative_Controls: NO_CONTROLS,
	};

	let Matrix = Evaluate::Derive(&[Row], &[]);

	assert_eq!(Matrix.Findings.len(), 1);

	assert_eq!(
		Matrix.Findings[0].Kind,
		Finding_Kind::Probe_Without_Negative_Control
	);

	assert_eq!(Matrix.Coverage.Total_Probes.Value(), 1);

	assert_eq!(Matrix.Coverage.Probes_With_Negative_Control.Value(), 0);
}

#[test]
fn Probe_With_Negative_Control_Passes() {
	const CONTROLS: &[Negative_Control] = &[Negative_Control {
		Kind: ::VerificationMatrix::Model::Control_Kind::Scenario,

		Reference: "runner-negative-control",
	}];

	const EVIDENCE: &[Evidence_Reference] = &[Evidence_Reference {
		Schema: "land.verification.outcome/1",

		Path: "<Output stem>.outcomes.json",
	}];

	let Row = Row {
		ID: "test.probe-with-control",

		Kind: Invariant_Kind::Contract_Invariant,

		Statement: "test probe with control",

		Source: "test",

		Structural_Gates: NO_GATES,

		Unit_Tests: NO_TESTS,

		Vitest_Tests: NO_TESTS,

		Packaged_Probes: {
			let Eliminated: &[Probe_Reference] = &[Probe_Reference {
				Scenario: "conformance-statusbar-prettier",

				Token: "status-item-once",

				Evidence: EVIDENCE,

				Negative_Controls: CONTROLS,
			}];

			Eliminated
		},

		Evidence: NO_EVIDENCE,

		Negative_Controls: NO_CONTROLS,
	};

	let Matrix = Evaluate::Derive(&[Row], &[]);

	assert!(Matrix.Findings.is_empty(), "{:?}", Matrix.Findings);

	assert_eq!(Matrix.Coverage.Total_Probes.Value(), 1);

	assert_eq!(Matrix.Coverage.Probes_With_Negative_Control.Value(), 1);

	assert_eq!(Matrix.Coverage.Rows_With_Negative_Control.Value(), 1);
}

#[test]
fn Every_Probe_Names_A_Negative_Control() {
	let Matrix = Evaluate::Derive(super::Rows(), Registry::Gaps());

	assert_eq!(
		Matrix.Coverage.Total_Probes.Value(),
		Matrix.Coverage.Probes_With_Negative_Control.Value(),
		"every packaged probe must name a negative control: {}",
		Matrix.Coverage.Summary()
	);

	assert!(Matrix.Coverage.Total_Probes.Value() > 0);
}

/// Synthetic open gap so the typing invariant stays exercised while the
/// registry itself has no missing-check gaps.
const SYNTHETIC_GAP: Gap = Gap {
	ID: "bugclass.synthetic-gap",

	Statement: "synthetic gap for the typing invariant",

	Module: "Element/Maintain/Configuration/Source/VerificationMatrix/Tests.rs",

	Reason: "synthetic gap proves the typing invariant without an open registry gap",
};

fn Collect_Gap_Violations(Rows: &[Row], Gaps: &[Gap]) -> Vec<String> {
	let Row_IDs: BBTreeSet<&str> = Rows.iter().map(|Row| Row.ID).collect();

	let mut Violations: Vec<String> = Vec::new();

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
		Collect_Gap_Violations(super::Rows(), Registry::Gaps()),
		Vec::<String>::new(),
		"registered gaps must be typed and unclaimed"
	);

	const SYNTHETIC_GAPS: &[Gap] = &[SYNTHETIC_GAP];

	assert_eq!(
		Collect_Gap_Violations(super::Rows(), SYNTHETIC_GAPS),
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

	const UNTYPED: &[Gap] = &[Gap {
		ID: "synthetic-gap",

		Statement: "untyped synthetic gap",

		Module: "",

		Reason: "",
	}];

	assert_eq!(
		Collect_Gap_Violations(super::Rows(), UNTYPED),
		vec![
			String::from("gap id is not typed as bugclass: synthetic-gap"),
			String::from("gap has an empty reason: synthetic-gap"),
		],
		"an untyped gap with an empty reason must be reported"
	);

	let Matrix = Evaluate::Derive(super::Rows(), SYNTHETIC_GAPS);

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
	let Matrix = Evaluate::Derive(super::Rows(), Registry::Gaps());

	let First = Render::Markdown(&Matrix);

	let Second = Render::Markdown(&Matrix);

	assert_eq!(First, Second);

	assert!(First.contains("# Land Verification Matrix"));

	assert!(First.contains("| ownership.artifact-producer |"));

	assert!(First.contains("## Missing-Check Gaps"));

	assert!(First.contains("bugclass.generated-doc-links"));

	let Empty = Evaluate::Derive(&[], &[]);

	assert!(
		Render::Markdown(&Empty).ends_with("## Missing-Check Gaps\n\nNone.\n"),
		"empty gaps must render as None."
	);
}

#[test]
fn Unmapped_Derivation_Gates_Are_Rejected() {
	let Matrix = Evaluate::Derive(&[], &[]);

	let mut Errors: Vec<String> = Vec::new();

	super::Gate::Validate_Derivation_Gate_Coverage(&Matrix, &mut Errors);

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		assert!(
			Errors.iter().any(|Each| {
				Each.contains(Gate.Name)
					&& Each.contains(
						"is not mapped by any verification matrix row",
					)
			}),
			"missing derivation-gate coverage error for `{}`: {Errors:?}",
			Gate.Name
		);
	}
}

#[test]
fn Unmapped_Validators_Are_Rejected() {
	let Matrix = Evaluate::Derive(&[], &[]);

	let mut Errors: Vec<String> = Vec::new();

	super::Gate::Validate_Validator_Coverage(&Matrix, &mut Errors);

	for Validator in crate::Registry::Validators::Fn() {
		assert!(
			Errors.iter().any(|Each| {
				Each.contains(Validator.Name)
					&& Each.contains(
						"is not mapped by any verification matrix row",
					)
			}),
			"missing validator coverage error for `{}`: {Errors:?}",
			Validator.Name
		);
	}
}

#[test]
fn Generated_Rows_Cover_Every_Registered_Validator_And_Derivation_Gate() {
	let Rows = super::Rows();

	let Validators = crate::Registry::Validators::Fn();

	let Gates = crate::Registry::Derivation::Gates::Fn();

	assert_eq!(
		Rows.len(),
		Registry::Rows().len() + Validators.len() + Gates.len(),
		"full rows must be the authored rows plus one generated coverage row per registered validator and derivation gate"
	);

	for Validator in Validators {
		assert!(
			Rows.iter().any(|Row| {
				Row.ID == Validator.Name
					&& Row.Kind == Validator.Kind
					&& Row.Statement == Validator.Description
					&& Row.Source == Validator.Source
					&& Row.Structural_Gates.len() == 1
					&& Row.Structural_Gates[0].Kind == Gate_Kind::Validator
					&& Row.Structural_Gates[0].Name == Validator.Name
					&& Row.Unit_Tests == Validator.Unit_Tests
					&& Row.Vitest_Tests == Validator.Vitest_Tests
					&& Row.Negative_Controls == Validator.Negative_Controls
			}),
			"validator `{}` must have one generated coverage row",
			Validator.Name
		);
	}

	for Gate in Gates {
		assert!(
			Rows.iter().any(|Row| {
				Row.ID == Gate.Name
					&& Row.Kind == Gate.Kind
					&& Row.Statement == Gate.Description
					&& Row.Source == Gate.Source
					&& Row.Structural_Gates.len() == 1
					&& Row.Structural_Gates[0].Kind == Gate_Kind::Gate
					&& Row.Structural_Gates[0].Name == Gate.Name
					&& Row.Unit_Tests == Gate.Unit_Tests
					&& Row.Vitest_Tests == Gate.Vitest_Tests
					&& Row.Negative_Controls == Gate.Negative_Controls
			}),
			"derivation gate `{}` must have one generated coverage row",
			Gate.Name
		);
	}

	let Matrix = Evaluate::Derive(Rows, Registry::Gaps());

	assert!(
		Matrix.Findings.is_empty(),
		"full matrix findings: {:?}",
		Matrix.Findings
	);
}

#[test]
fn Generated_Rows_Own_Derivation_Gate_Anchors_And_Remove_Authored_Rows() {
	let Authored = Registry::Rows();

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		assert!(
			Authored.iter().all(|Row| {
				Row.Structural_Gates.iter().all(|Each| {
					!(Each.Kind == Gate_Kind::Gate && Each.Name == Gate.Name)
				})
			}),
			"derivation gate `{}` must be owned by its generated descriptor row, not an authored row",
			Gate.Name
		);
	}

	let Rows = super::Rows();

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		let Row =
			Rows.iter().find(|Row| Row.ID == Gate.Name).unwrap_or_else(|| {
				panic!("missing generated row for `{}`", Gate.Name)
			});

		assert_eq!(Row.Kind, Gate.Kind);

		assert_eq!(Row.Source, Gate.Source);

		assert_eq!(Row.Unit_Tests, Gate.Unit_Tests);

		assert_eq!(Row.Vitest_Tests, Gate.Vitest_Tests);

		assert_eq!(Row.Negative_Controls, Gate.Negative_Controls);
	}
}

#[test]
fn Generated_Rows_Are_Deterministic_And_Descriptors_Validate() {
	let Descriptors = super::Descriptors();

	assert_eq!(
		Descriptors.len(),
		crate::Registry::Validators::Fn().len()
			+ crate::Registry::Derivation::Gates::Fn().len()
	);

	for Descriptor in Descriptors {
		Validate_Gate_Descriptor(Descriptor)
			.unwrap_or_else(|Why| panic!("{Why}"));
	}

	let First =
		Render::JSON(&Evaluate::Derive(super::Rows(), Registry::Gaps()))
			.expect("first matrix JSON");

	let Second =
		Render::JSON(&Evaluate::Derive(super::Rows(), Registry::Gaps()))
			.expect("second matrix JSON");

	assert_eq!(First, Second);
}

#[test]
fn Render_JSON_Carries_The_Schema_And_Coverage() {
	let Matrix = Evaluate::Derive(super::Rows(), Registry::Gaps());

	let Text = Render::JSON(&Matrix).expect("matrix JSON");

	assert!(Text.contains("\"Schema\": \"Land.VerificationMatrix/1\""));

	assert!(Text.contains("\"Total_Rows\":"));

	assert!(Text.ends_with('\n'));
}

use bbtree::unsync::BBTreeSet;
use ::VerificationMatrix::{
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
		Validate_Gate_Descriptor,
	},
	Registry,
	Render,
};
