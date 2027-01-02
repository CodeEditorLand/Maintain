//! # VerificationMatrix::Registry: the authored invariant, gate, test, probe, evidence and negative-control table
//!
//! ## Contract
//!
//! - `Rows()`: the authored invariant rows. Each one maps an ownership
//!   invariant, contract invariant or bug-class rule to the structural gates,
//!   tests, packaged probes, evidence and negative controls that verify it;
//!   rows also cover the Rest fact families and the generated VS Code
//!   absorption consumers (Rest.Fact.* and Mountain.Consumer.* ledger rows).
//! - `Generated_Rows(Descriptors)`: the procedural coverage rows for every
//!   registered validator and derivation gate, derived from the canonical
//!   registry descriptors (`Registry::Validators::Fn` and
//!   `Registry::Derivation::Gates::Fn` through Maintain's
//!   `VerificationMatrix::Rows`). Each generated row carries the descriptor's
//!   typed `Kind`, owning `Source`, real `Unit_Tests`/`Vitest_Tests` anchors
//!   and `Negative_Controls`; the derivation-gate descriptors are the one owner
//!   of those rows, so no authored derivation-gate row exists beside them.
//!   Coverage never depends on a hand-maintained validator/gate list: a new
//!   registered validator or derivation gate is covered the moment it is
//!   registered.
//! - `Gate_Inputs()`: explicit input declarations (files, owners, digests) for
//!   every named `Gate::Fn` gate referenced by the matrix rows or ledger gates,
//!   derived from the `GeneratorRegistry` rows whose `Gate` names each gate plus
//!   shared harness/profile bases and minimal extras (`Gate_Inputs::Fn`), so
//!   change-impact selection maps changed files and generator rows to those
//!   gates without falling back to the full matrix.
//! - `Gaps()`: known bug-class rules whose validator module exists but is not
//!   registered yet, or whose validator does not exist yet. These are reported
//!   as missing-check findings by the validator and are not claimed as covered
//!   matrix rows.
//! - `MUST` name only real owners: `Validate::Registry` validators, `Gate::Fn`
//!   gates, built-in scenarios in `Scenario::Builtin`, test anchors that exist
//!   on disk, and evidence artifacts that exist or are output templates written
//!   by `Maintain Test --Scenario`.
//!
//! ## Limits
//!
//! - Static authored rows only; the gate validates references against the tree.
//!   Adding a validator or packaged conformance scenario without adding its row
//!   makes `VerificationMatrix::Gate::Check` fail.

const fn Validator(Name: &'static str) -> Gate_Reference {
	Gate_Reference { Kind: Gate_Kind::Validator, Name }
}

const fn Gate(Name: &'static str) -> Gate_Reference {
	Gate_Reference { Kind: Gate_Kind::Gate, Name }
}

const fn Test(Path: &'static str, Name: &'static str) -> Test_Reference {
	Test_Reference { Path, Name }
}

const fn Scenario_Control(Reference: &'static str) -> Negative_Control {
	Negative_Control { Kind: Control_Kind::Scenario, Reference }
}

const fn Unit_Control(Reference: &'static str) -> Negative_Control {
	Negative_Control { Kind: Control_Kind::Unit_Test, Reference }
}

const fn Vitest_Control(Reference: &'static str) -> Negative_Control {
	Negative_Control { Kind: Control_Kind::Vitest_Test, Reference }
}

const fn Evidence(
	Schema: &'static str,

	Path: &'static str,
) -> Evidence_Reference {
	Evidence_Reference { Schema, Path }
}

const fn Probe(
	Scenario: &'static str,

	Token: &'static str,

	Evidence: &'static [Evidence_Reference],

	Negative_Controls: &'static [Negative_Control],
) -> Probe_Reference {
	Probe_Reference { Scenario, Token, Evidence, Negative_Controls }
}

const OWNERSHIP_EVIDENCE: &[Evidence_Reference] = &[Evidence(
	"Land.Ownership/1",
	".config/land/generated/ownership/Ownership.toml",
)];

const PROBE_EVIDENCE: &[Evidence_Reference] = &[
	Evidence("land.verification.outcome/1", "<Output stem>.outcomes.json"),
	Evidence("land.scenario-runner.report/1", "<Output>"),
];

const REPORT_EVIDENCE: &[Evidence_Reference] =
	&[Evidence("land.scenario-runner.report/1", "<Output>")];

const PLAN_EVIDENCE: &[Evidence_Reference] = &[
	Evidence("land.scenario-runner.report/1", "<Output>"),
	Evidence("land.production-parity.report/1", "<Output stem>.parity.json"),
];

const RUNNER_NEGATIVE: &[Negative_Control] =
	&[Scenario_Control("runner-negative-control")];

const CONFORMANCE_NEGATIVE: &[Negative_Control] = &[
	Scenario_Control("runner-negative-control"),
	Unit_Control(
		"Element/Maintain/Test/Scenario/Conformance/Evaluates_Conformance_Invariants.rs#Evaluates_Conformance_Invariants",
	),
	Unit_Control(
		"Element/Maintain/Test/Scenario/Conformance/Evaluates_Conformance_Effect_And_Exact_Identity_Invariants.rs#Evaluates_Conformance_Effect_And_Exact_Identity_Invariants",
	),
];

const ASSERTION_NEGATIVE: &[Negative_Control] = &[
	Scenario_Control("runner-negative-control"),
	Unit_Control(
		"Element/Maintain/Test/Scenario/Assertion/Evaluates_Typed_Assertion_Rules.rs#Evaluates_Typed_Assertion_Rules",
	),
];

const PROBE_STATUS_ITEM: &[Probe_Reference] = &[Probe(
	"conformance-statusbar-prettier",
	"status-item-once",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_STATUSBAR_DUPLICATES: &[Probe_Reference] = &[Probe(
	"conformance-statusbar-prettier",
	"statusbar-duplicates-absent",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_DOM_IDS: &[Probe_Reference] = &[Probe(
	"conformance-dom-identity",
	"dom.ids.unique",
	PROBE_EVIDENCE,
	ASSERTION_NEGATIVE,
)];

const PROBE_SCM_PROVIDER: &[Probe_Reference] = &[Probe(
	"conformance-scm-git-changes",
	"scm-provider-once",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_SCM_ROWS: &[Probe_Reference] = &[Probe(
	"conformance-scm-git-changes",
	"scm-rows-match-git",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_GIT_ROUND_TRIP: &[Probe_Reference] = &[Probe(
	"conformance-scm-git-changes",
	"git-action-round-trip",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_EDIT_ONCE: &[Probe_Reference] = &[Probe(
	"conformance-extension-roundtrip",
	"edit.marker.once",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_FORMAT_ONCE: &[Probe_Reference] = &[Probe(
	"conformance-prettier-format-once",
	"editors.format.exact-text",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_TOAST_ONCE: &[Probe_Reference] = &[Probe(
	"conformance-extension-roundtrip",
	"toast-once-per-request",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_DIALOG_ONCE: &[Probe_Reference] = &[Probe(
	"conformance-extension-roundtrip",
	"dialog-once-per-request",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_COMMAND_ONCE: &[Probe_Reference] = &[Probe(
	"conformance-extension-roundtrip",
	"command-executed-once",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_LANGUAGE_PROVIDERS: &[Probe_Reference] = &[Probe(
	"conformance-language-providers",
	"language-providers-unique",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_EXTENSION_HOST_CLEAN: &[Probe_Reference] = &[Probe(
	"conformance-extension-host-log",
	"extension-host-clean",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_EXTENSION_SUITES: &[Probe_Reference] = &[Probe(
	"conformance-extension-suites",
	"extension-suites.passed-all",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const PROBE_SESSION_SCOPE_RESTART: &[Probe_Reference] = &[Probe(
	"conformance-session-scope-restart",
	"restart-two-session-scope",
	PROBE_EVIDENCE,
	ASSERTION_NEGATIVE,
)];

const PROBE_TERMINAL: &[Probe_Reference] = &[Probe(
	"conformance-terminal",
	"terminal.marker.once",
	PROBE_EVIDENCE,
	ASSERTION_NEGATIVE,
)];

const PROBE_RUNTIME_ATTACH: &[Probe_Reference] = &[Probe(
	"runtime-probe-attach",
	"repl-ready",
	REPORT_EVIDENCE,
	RUNNER_NEGATIVE,
)];

const PROBE_PRODUCTION_PARITY: &[Probe_Reference] = &[Probe(
	"production-parity-plan",
	"parity-package",
	PLAN_EVIDENCE,
	RUNNER_NEGATIVE,
)];

const PROBE_PACKAGE_BINDING: &[Probe_Reference] = &[Probe(
	"conformance-package-binding",
	"package.binding",
	PROBE_EVIDENCE,
	CONFORMANCE_NEGATIVE,
)];

const SCENARIO_TESTS: &[Test_Reference] = &[
	Test(
		"Element/Maintain/Test/Scenario/Conformance/Evaluates_Conformance_Invariants.rs",
		"Evaluates_Conformance_Invariants",
	),
	Test(
		"Element/Maintain/Test/Scenario/Runner/Runs_The_Typed_Assertion_Negative_Control.rs",
		"Runs_The_Typed_Assertion_Negative_Control",
	),
];

const SCENARIO_PARSE_TESTS: &[Test_Reference] = &[
	Test(
		"Element/Maintain/Test/Scenario/Builtin/Parses_Every_Builtin_Scenario.rs",
		"Parses_Every_Builtin_Scenario",
	),
	Test(
		"Element/Maintain/Test/Scenario/Builtin/Parses_The_Conformance_Scenarios.rs",
		"Parses_The_Conformance_Scenarios",
	),
];

const OWNERSHIP_TESTS: &str =
	"Element/Maintain/Configuration/Source/Ownership/Tests.rs";

const SIZE_BUDGET_TESTS: &str =
	"Element/Maintain/Configuration/Source/Ownership/Size/Tests.rs";

const MATRIX_TESTS: &str =
	"Element/Maintain/Configuration/Source/VerificationMatrix/Tests.rs";

/// The authored verification matrix rows.
pub fn Rows() -> &'static [Row] {
	&[]
}

pub fn Generated_Rows(Descriptors: &'static [Gate_Descriptor]) -> Vec<Row> {
	let mut Out: Vec<Row> = Vec::with_capacity(Descriptors.len());

	for Descriptor in Descriptors {
		Out.push(Row {
			ID: Descriptor.Reference.Name,

			Kind: Descriptor.Kind,

			Statement: Descriptor.Description,

			Source: Descriptor.Source,

			Structural_Gates: std::slice::from_ref(&Descriptor.Reference),

			Unit_Tests: Descriptor.Unit_Tests,

			Vitest_Tests: Descriptor.Vitest_Tests,

			Packaged_Probes: &[],

			Evidence: &[],

			Negative_Controls: Descriptor.Negative_Controls,
		});
	}

	Out
}

/// Explicit inputs for named `Gate::Fn` gates referenced by the matrix or
/// ledger; derived from `GeneratorRegistry` rows whose `Gate` names the gate
/// plus the shared harness/profile bases and minimal extras in `Gate_Inputs`.
pub fn Gate_Inputs() -> &'static [Gate_Input] {
	crate::Gate_Inputs::Fn()
}

/// Known bug-class rules with no effective registered check yet.
pub fn Gaps() -> &'static [Gap] {
	static GAPS: &[Gap] = &[];

	GAPS
}

use super::Model::{
	Control_Kind,
	Evidence_Reference,
	Gap,
	Gate_Descriptor,
	Gate_Input,
	Gate_Kind,
	Gate_Reference,
	Invariant_Kind,
	Negative_Control,
	Probe_Reference,
	Row,
	Test_Reference,
};
