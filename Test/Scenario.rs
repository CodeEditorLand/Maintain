//! # Scenario: selftests of the Rust scenario runner core
//!
//! ## Contract
//!
//! - `Parses_Every_Builtin_Scenario`: every embedded TOML definition parses
//!   through `Scenario::Builtin::All`, keeps its schema identifier and has a
//!   non-empty step list.
//! - `Emits_The_Scenario_Schema_Artifact`: `Schema::JSON` emits the
//!   `land.scenario-runner.schema/1` JSON Schema with the closed action
//!   vocabulary.
//! - `Runs_The_No_Launch_Selftest_Scenario`:
//!   `Runner::Entry::Run::Fn("runner-selftest")` passes three steps, skips one
//!   and finalizes a `PASS` report with the external
//!   `land.scenario-runner.report/1` schema.
//! - `Runs_The_Typed_Assertion_Negative_Control`: `Runner::Entry::Run::Fn(
//!   "runner-negative-control")` passes every step (wrong assertions and broken
//!   conformance fixtures invert through `Expect = "fail"`) and records one
//!   `land.verification.outcome/1` document per typed `assert` and
//!   `conformance-assert` step; the raw outcome verdicts match the declared
//!   positive/negative step counts.
//! - `Evaluates_Typed_Assertion_Rules`: the pure `Assertion` owner accepts
//!   exact, ordered, multiset, count, uniqueness, existence, numeric-bounds and
//!   predicate rules and fails duplicates, wrong bounds and missing paths.
//! - `Exposes_The_Observer_Catalog`: every named CDP observer has a read-only
//!   expression.
//! - `Emits_The_Outcome_Schema_Artifact`: the standalone outcome schema carries
//!   the typed assertion vocabulary and `land.verification.outcome/1`.
//! - `Parses_The_Conformance_Scenarios`: every packaged conformance definition
//!   parses through `Schema::Parse` and uses only declared actions/arguments.
//! - `Resolves_Extension_Suite_Launch_Arguments`: the manifest
//!   `extensions.suites` launch rows resolve into the packaged app argv, with
//!   relative paths anchored to the staging root, a temporary workspace folder
//!   appended, the run-scoped `--user-data-dir` added and a missing launch
//!   contract refused.
//! - `Parses_The_Last_Run_Segment`: the segment parser takes the last host
//!   start, counts failed activations, proposal violations and git errors and
//!   ignores an earlier run.
//! - `Builds_And_Validates_The_Parity_Environment`: the launch-environment
//!   contract accepts snapshot/live environments and refuses forbidden keys.
//! - `Composes_The_Conformance_Child_Environment`: the validated conformance
//!   map stays at its five allowed keys, the platform runtime baseline is a
//!   closed allowlist disjoint from the forbidden and validated keys, and
//!   `Compose` overlays the validated map over it.
//! - `MUST` stay no-launch: every test runs in-process without starting a
//!   process, opening a socket or writing a report file.
//!
//! ## Limits
//!
//! - Covers the schema, the declarative executor, the pure log parser and the
//!   launch-environment contract; adapters are covered by the external
//!   extracted parity harness until the build hold is lifted.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[test]
fn Parses_Every_Builtin_Scenario() {
	let All =
		::Scenario::Builtin::All().expect("every built-in scenario parses");

	assert_eq!(All.len(), 15);

	let Identifiers: Vec<&str> =
		All.iter().map(|Value| Value.ID.as_str()).collect();

	assert!(Identifiers.contains(&"production-parity-plan"));

	assert!(Identifiers.contains(&"runtime-probe-attach"));

	assert!(Identifiers.contains(&"runner-selftest"));

	assert!(Identifiers.contains(&"runner-negative-control"));

	assert!(Identifiers.contains(&"conformance-statusbar-prettier"));

	assert!(Identifiers.contains(&"conformance-scm-git-changes"));

	assert!(Identifiers.contains(&"conformance-prettier-format-once"));

	assert!(Identifiers.contains(&"conformance-extension-roundtrip"));

	assert!(Identifiers.contains(&"conformance-language-providers"));

	assert!(Identifiers.contains(&"conformance-dom-identity"));

	assert!(Identifiers.contains(&"conformance-terminal"));

	assert!(Identifiers.contains(&"conformance-extension-host-log"));

	assert!(Identifiers.contains(&"conformance-extension-suites"));

	assert!(Identifiers.contains(&"conformance-session-scope-restart"));

	assert!(Identifiers.contains(&"conformance-package-binding"));

	for Value in &All {
		assert_eq!(Value.Schema, ::Scenario::Model::SCENARIO_SCHEMA);

		assert!(!Value.Steps.is_empty());

		assert!(Value.Report_Title().len() > 0);
	}
}

#[test]
fn Emits_The_Scenario_Schema_Artifact() {
	let Text = ::Scenario::Schema::JSON();

	let Value: serde_json::Value =
		serde_json::from_str(&Text).expect("schema JSON parses");

	assert_eq!(Value["$id"], "land.scenario-runner.schema/1");

	let Actions = Value["properties"]["Steps"]["items"]["properties"]["Action"]
		["enum"]
		.as_array()
		.expect("action enum");

	assert!(Actions.iter().any(|Value| Value == "parity-report"));

	assert!(Actions.iter().any(|Value| Value == "log-analyze"));

	assert!(Actions.iter().any(|Value| Value == "cdp-evaluate"));

	assert!(Actions.iter().any(|Value| Value == "assert"));

	assert!(Actions.iter().any(|Value| Value == "conformance-assert"));

	assert!(Actions.iter().any(|Value| Value == "observe"));

	assert!(Actions.iter().any(|Value| Value == "git-fixture"));

	assert!(Actions.iter().any(|Value| Value == "git-stage"));

	assert!(Actions.iter().any(|Value| Value == "git-unstage"));

	assert!(Actions.iter().any(|Value| Value == "git-observe"));

	assert!(Actions.iter().any(|Value| Value == "diagnostics"));

	assert!(Actions.iter().any(|Value| Value == "packaged-launch"));

	assert!(Actions.iter().any(|Value| Value == "extension-suite"));

	assert!(Actions.iter().any(|Value| Value == "workbench-command"));

	assert!(Actions.iter().any(|Value| Value == "extension-fixture"));

	assert!(Actions.iter().any(|Value| Value == "package-binding"));
}

#[test]
fn Runs_The_No_Launch_Selftest_Scenario() {
	let Root =
		TestSupport::Scratch::Dir::Fn("land-scenario-runner", "selftest");

	let Overrides: BBTreeMap<String, String> = BBTreeMap::new();

	let Result = ::Scenario::Runner::Entry::Run::Fn(
		&Root,
		"runner-selftest",
		false,
		&Overrides,
	)
	.expect("runner-selftest runs");

	assert_eq!(Result.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	assert_eq!(Result.Report.Summary.Total, 4);

	assert_eq!(Result.Report.Summary.Passed, 3);

	assert_eq!(Result.Report.Summary.Skipped, 1);

	assert_eq!(Result.Report.Summary.Failed, 0);

	assert_eq!(Result.Report.Schema, "land.scenario-runner.report/1");

	let Markdown = ::Scenario::Report::Markdown(&Result.Report);

	assert!(Markdown.contains("# Scenario report"));

	assert!(Markdown.contains("| skipped | SKIP |"));
}

#[test]
fn Parses_The_Last_Run_Segment() {
	let Segment = ::Scenario::Log::Segment::Parse(
		concat!(
			"2026-12-28 09:00:00.000 [info] Extension host with pid 1000 started\n",
			"2026-12-28 09:00:01.000 [error] stale old run error\n",
			"2026-12-28 10:00:00.000 [info] Extension host with pid 4321 started\n",
			"2026-12-28 10:00:01.000 [info] ExtensionService#_doActivateExtension vscode.git, startup: true, activationEvent: 'onStartupFinished'\n",
			"2026-12-28 10:00:02.000 [error] Activating extension esbenp.prettier-vscode failed due to an error:\n",
			"Error: Extension 'esbenp.prettier-vscode' CANNOT use API proposal: notebookContentProvider\n",
			"2026-12-28 10:00:03.000 [error] [vscode.git] provider FAILED with error: spawn git ENOENT\n",
			"2026-12-28 10:00:04.000 [info] Extension 'vscode.git' is already registered\n",
			"2026-12-28 10:00:05.000 [warn] Extension 'ms-vscode.js-debug' CANNOT use API proposal: debugVisualization\n",
			"2026-12-28 10:00:06.000 [error] Prettier server crashed\n",
			"2026-12-28 10:00:07.000 [error] Prettier server crashed\n",
		),
		40,
	);

	assert!(Segment.Found);

	assert_eq!(
		Segment.Start.as_ref().map(|Value| Value.Process_ID),
		Some(4321)
	);

	assert_eq!(Segment.Activation_Events.len(), 1);

	assert_eq!(Segment.Failed_Activations.len(), 1);

	assert_eq!(
		Segment.Failed_Activations[0].Proposal.as_deref(),
		Some("notebookContentProvider")
	);

	assert_eq!(Segment.Proposal_Violations.len(), 1);

	assert_eq!(Segment.Duplicate_Registrations.len(), 1);

	assert_eq!(Segment.Git_Provider_Failures.len(), 1);

	assert_eq!(Segment.Error_Line_Count, 3);

	assert_eq!(Segment.Prettier_Error_Line_Count, 2);

	assert_eq!(Segment.Git_Error_Line_Count, 1);
}

#[test]
fn Runs_The_Typed_Assertion_Negative_Control() {
	let Root = TestSupport::Scratch::Dir::Fn(
		"land-scenario-runner",
		"negative-control",
	);

	let Overrides: BBTreeMap<String, String> = BBTreeMap::new();

	let Definition = ::Scenario::Builtin::Find("runner-negative-control")
		.expect("runner-negative-control definition");

	let Total = Definition.Steps.len();

	let Expected_Fail = Definition
		.Steps
		.iter()
		.filter(|Step| Step.Expect.as_deref() == Some("fail"))
		.count();

	let Expected_Pass = Total - Expected_Fail;

	let Result = ::Scenario::Runner::Entry::Run::Fn(
		&Root,
		"runner-negative-control",
		false,
		&Overrides,
	)
	.expect("runner-negative-control runs");

	assert_eq!(Result.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	assert_eq!(Result.Report.Summary.Total, Total);

	assert_eq!(Result.Report.Summary.Passed, Total);

	assert_eq!(Result.Report.Summary.Failed, 0);

	assert_eq!(Result.Report.Summary.Errored, 0);

	let Outcomes = Result
		.Artifacts
		.get("outcomes")
		.and_then(serde_json::Value::as_array)
		.expect("outcome documents recorded");

	assert_eq!(Outcomes.len(), Total);

	assert!(Outcomes.iter().all(|Outcome| {
		Outcome["schema"] == "land.verification.outcome/1"
			&& Outcome["results"].is_array()
	}));

	let Raw_Pass =
		Outcomes.iter().filter(|Outcome| Outcome["verdict"] == "PASS").count();

	let Raw_Fail =
		Outcomes.iter().filter(|Outcome| Outcome["verdict"] == "FAIL").count();

	assert_eq!(
		Raw_Pass, Expected_Pass,
		"positive steps record raw PASS outcomes"
	);

	assert_eq!(
		Raw_Fail, Expected_Fail,
		"Expect=fail steps record raw FAIL outcomes while the step passes"
	);

	assert_eq!(Raw_Pass + Raw_Fail, Total);
}

#[test]
fn Evaluates_Typed_Assertion_Rules() {
	use ::Scenario::Assertion;

	let Actual = serde_json::json!({
		"count": 1,
		"entries": [
			{"ariaLabel": "check  Prettier", "id": "prettier.status"},
			{"ariaLabel": "Git", "id": "git.status"}
		],
		"id": "prettier.status"
	});

	let Rules = Assertion::Parse_List(
		r#"[
			{"kind":"equal","path":"id","expected":"prettier.status"},
			{"kind":"count","path":"entries","expected":2},
			{"kind":"unique-by-key","path":"entries","key":"id","expected":2},
			{"kind":"exists","path":"entries[0].ariaLabel"},
			{"kind":"absent","path":"entries[9].ariaLabel"},
			{"kind":"numeric-bounds","path":"count","minimum":1,"maximum":1},
			{"kind":"predicate","path":"entries[id=prettier.status][0].ariaLabel","operator":"contains","operand":"Prettier"},
			{"kind":"predicate","path":"entries[id=prettier.status][0].ariaLabel","operator":"occurs-once","operand":"Prettier"}
		]"#,
	)
	.expect("rules parse");

	let Outcome =
		Assertion::Evaluate_Outcome(&Actual, &Rules, "test", "step", None);

	assert_eq!(Outcome.Verdict, "PASS");

	assert_eq!(Outcome.Summary.Total, 8);

	assert_eq!(Outcome.Summary.Failed, 0);

	assert_eq!(Outcome.Results.len(), 8);

	assert!(Outcome.Results.iter().all(|Item| Item.Pass));

	let Wrong = Assertion::Parse_List(
		r#"[
			{"kind":"equal","path":"id","expected":"git.status"},
			{"kind":"array-equal","path":"entries","expected":[]},
			{"kind":"multiset-equal","path":"entries","expected":[{"id":"prettier.status"}]},
			{"kind":"unique-by-key","path":"entries","key":"ariaLabel"},
			{"kind":"numeric-bounds","path":"count","minimum":2},
			{"kind":"predicate","path":"id","operator":"starts-with","operand":"esbenp"},
			{"kind":"equal","path":"missing","expected":null}
		]"#,
	)
	.expect("wrong rules parse");

	let Failing = Assertion::Evaluate(&Actual, &Wrong);

	assert_eq!(Failing.len(), 7);

	assert!(
		Failing.iter().all(|Item| !Item.Pass),
		"every wrong assertion must fail"
	);
}

#[test]
fn Exposes_The_Observer_Catalog() {
	use ::Scenario::Observer;

	let Identifiers = Observer::Identifiers();

	assert_eq!(Identifiers.len(), 12);

	for Name in Identifiers {
		assert!(
			!Observer::Expression(Name)
				.expect("every observer has an expression")
				.trim()
				.is_empty()
		);
	}

	assert!(Observer::Expression("statusbar").is_some());

	assert!(Observer::Expression("scm").is_some());

	assert!(Observer::Expression("language-providers").is_some());

	assert!(Observer::Expression("session-scope").is_some());

	assert!(Observer::Expression("effects").is_some());

	assert!(Observer::Expression("sky-bridge").is_some());

	assert!(Observer::Expression("unknown-observer").is_none());
}

#[test]
fn Emits_The_Outcome_Schema_Artifact() {
	let Text = ::Scenario::Assertion::JSON_Schema();

	let Value: serde_json::Value =
		serde_json::from_str(&Text).expect("outcome schema JSON parses");

	assert_eq!(Value["$id"], "land.verification.outcome/1");

	let Assertions = Value["$defs"]["Assertion"]["oneOf"]
		.as_array()
		.expect("assertion oneOf");

	for Kind in [
		"equal",
		"array-equal",
		"multiset-equal",
		"count",
		"unique",
		"unique-by-key",
		"exists",
		"absent",
		"numeric-bounds",
		"predicate",
	] {
		assert!(
			Assertions
				.iter()
				.any(|Item| { Item["properties"]["kind"]["const"] == Kind }),
			"schema must declare assertion kind {Kind}"
		);
	}

	assert_eq!(
		Value["$defs"]["Outcome"]["properties"]["schema"]["const"],
		"land.verification.outcome/1"
	);
}

#[test]
fn Parses_The_Conformance_Scenarios() {
	use ::Scenario::Builtin;

	for ID in [
		"conformance-statusbar-prettier",
		"conformance-scm-git-changes",
		"conformance-prettier-format-once",
		"conformance-extension-roundtrip",
		"conformance-language-providers",
		"conformance-dom-identity",
		"conformance-terminal",
		"conformance-session-scope-restart",
		"conformance-package-binding",
	] {
		let Definition =
			Builtin::Find(ID).unwrap_or_else(|| panic!("{ID} parses"));

		assert_eq!(Definition.ID, ID);

		assert_eq!(Definition.Adapter, "packaged-tauri-cdp");

		assert!(!Definition.Steps.is_empty());

		assert_eq!(
			Definition.Metadata.get("mode").map(String::as_str),
			Some("packaged")
		);

		assert!(Definition.Metadata.contains_key("post_hold_command"));
	}

	let Log_Definition = Builtin::Find("conformance-extension-host-log")
		.expect("conformance-extension-host-log parses");

	assert_eq!(Log_Definition.Adapter, "packaged-log");

	assert_eq!(Log_Definition.Steps.len(), 1);

	let Suites_Definition = Builtin::Find("conformance-extension-suites")
		.expect("conformance-extension-suites parses");

	assert_eq!(Suites_Definition.Adapter, "packaged-extension-suites");

	assert_eq!(Suites_Definition.Steps.len(), 1);

	assert_eq!(Suites_Definition.Steps[0].Action, Action::ExtensionSuite);

	assert_eq!(Suites_Definition.Steps[0].Action.Label(), "extension-suite");

	let Session_Definition = Builtin::Find("conformance-session-scope-restart")
		.expect("conformance-session-scope-restart parses");

	assert_eq!(Session_Definition.Adapter, "packaged-tauri-cdp");

	assert_eq!(Session_Definition.Steps.len(), 6);

	assert!(
		Session_Definition
			.Steps
			.iter()
			.any(|Step| Step.ID == "restart-one-kill")
	);

	assert!(
		Session_Definition
			.Steps
			.iter()
			.any(|Step| Step.ID == "restart-two-kill")
	);
}

#[test]
fn Builds_And_Validates_The_Parity_Environment() {
	use ::Scenario::ProductionParity::Environment;

	let Snapshot = Environment::Build(
		"C:\\runs\\plan\\workspace",
		Some("C:\\runs\\plan\\profile-snapshot\\extensions"),
		"snapshot",
	)
	.expect("snapshot environment builds");

	assert_eq!(
		Snapshot.get("Open").map(String::as_str),
		Some("C:\\runs\\plan\\workspace")
	);

	assert_eq!(
		Snapshot.get("Lodge").map(String::as_str),
		Some("C:\\runs\\plan\\profile-snapshot\\extensions")
	);

	assert!(Environment::Validate(&Snapshot, "snapshot").Pass);

	let Live = Environment::Build(
		"C:\\runs\\plan\\workspace",
		Some("C:\\extensions"),
		"live",
	)
	.expect("live environment builds");

	assert!(!Live.contains_key("Lodge"));

	assert!(Environment::Validate(&Live, "live").Pass);

	assert!(
		Environment::Build("C:\\runs\\plan\\workspace", None, "snapshot")
			.is_err()
	);

	let mut Forbidden: BBTreeMap<String, String> = BBTreeMap::new();

	Forbidden.insert(String::from("Open"), String::from("C:\\w"));

	Forbidden.insert(String::from("Smoke"), String::from("1"));

	let Gate = Environment::Validate(&Forbidden, "snapshot");

	assert!(!Gate.Pass);

	assert!(Gate.Failed.contains(&String::from("noSyntheticSmokeDriver")));

	assert!(Gate.Failed.contains(&String::from("noForbiddenKeys")));
}

#[test]
fn Builds_And_Validates_The_Conformance_Environment() {
	use ::Scenario::ProductionParity::Environment;

	let Ports = Environment::Ports { CDP: 9333, REPL: 5052 };

	let Built = Environment::Build_For(
		Environment::Profile::Conformance,
		"C:\\runs\\plan\\workspace",
		Some("C:\\runs\\plan\\profile-snapshot\\extensions"),
		"snapshot",
		Some(Ports),
	)
	.expect("conformance environment builds");

	assert_eq!(
		Built.get("Open").map(String::as_str),
		Some("C:\\runs\\plan\\workspace")
	);

	assert_eq!(
		Built.get("Lodge").map(String::as_str),
		Some("C:\\runs\\plan\\profile-snapshot\\extensions")
	);

	assert_eq!(Built.get("CdpPort").map(String::as_str), Some("9333"));

	assert_eq!(Built.get("DebugREPL").map(String::as_str), Some("1"));

	assert_eq!(Built.get("DebugREPLPort").map(String::as_str), Some("5052"));

	let Gate = Environment::Validate_For(
		Environment::Profile::Conformance,
		&Built,
		"snapshot",
	);

	assert!(Gate.Pass, "{:?}", Gate.Failed);

	assert!(
		Gate.Checks.iter().any(|(Name, Pass)| {
			Name.as_str() == "cdpPortConfigured" && *Pass
		})
	);

	assert!(
		Gate.Checks.iter().any(|(Name, Pass)| {
			Name.as_str() == "debugReplEnabled" && *Pass
		})
	);

	// The production-parity profile keeps its original vocabulary.
	assert!(!Environment::Validate(&Built, "snapshot").Pass);

	// Conformance still refuses synthetic isolation keys.
	let mut Forbidden = Built.clone();

	Forbidden.insert(String::from("Smoke"), String::from("1"));

	Forbidden
		.insert(String::from("MountainSingleInstance"), String::from("Off"));

	let Forbidden_Gate = Environment::Validate_For(
		Environment::Profile::Conformance,
		&Forbidden,
		"snapshot",
	);

	assert!(!Forbidden_Gate.Pass);

	assert!(
		Forbidden_Gate.Failed.contains(&String::from("noSyntheticSmokeDriver"))
	);

	assert!(Forbidden_Gate.Failed.contains(&String::from("noForbiddenKeys")));

	assert!(
		Forbidden_Gate
			.Failed
			.contains(&String::from("noDebugREPLOrTestOverrides"))
	);

	assert!(
		Environment::Build_For(
			Environment::Profile::Conformance,
			"C:\\w",
			None,
			"live",
			None,
		)
		.is_err()
	);

	assert!(
		Environment::Build_For(
			Environment::Profile::Conformance,
			"C:\\w",
			None,
			"live",
			Some(Environment::Ports { CDP: 9333, REPL: 9333 }),
		)
		.is_err()
	);
}

#[test]
fn Composes_The_Conformance_Child_Environment() {
	use ::Scenario::ProductionParity::Environment;

	let Ports = Environment::Ports { CDP: 9333, REPL: 5052 };

	let Launch = Environment::Build_For(
		Environment::Profile::Conformance,
		"C:\\runs\\plan\\workspace",
		Some("C:\\runs\\plan\\profile-snapshot\\extensions"),
		"snapshot",
		Some(Ports),
	)
	.expect("conformance environment builds");

	assert_eq!(Launch.len(), 5);

	for Key in [
		"Smoke",
		"VSCODE_SMOKE_TEST_DRIVER",
		"USER_DATA_PATH",
		"LAND_TAURI_DISABLE_LODGE",
		"MountainSingleInstance",
		"LandTestMode",
		"Probe",
		"DisableExtensions",
		"Skip",
		"Extend",
		"Ship",
		"VSCODE_TEST",
		"ELECTRON_RUN_AS_NODE",
	] {
		assert!(!Launch.contains_key(Key));
	}

	for Key in Environment::PLATFORM_KEYS {
		assert!(
			!Environment::FORBIDDEN.contains(&Key),
			"platform key {Key} is forbidden"
		);

		assert!(
			!Environment::CONFORMANCE_FORBIDDEN.contains(&Key),
			"platform key {Key} is conformance-forbidden"
		);

		assert!(
			!Environment::CONFORMANCE_ALLOWED.contains(&Key),
			"platform key {Key} is a validated launch key"
		);
	}

	let Platform = Environment::Platform();

	for Key in Platform.keys() {
		assert!(
			Environment::PLATFORM_KEYS.contains(&Key.as_str()),
			"unexpected platform key {Key}"
		);

		assert!(!Launch.contains_key(Key));
	}

	let Child = Environment::Compose(&Launch);

	assert_eq!(Child.len(), Platform.len() + Launch.len());

	for (Key, Value) in &Launch {
		assert_eq!(Child.get(Key), Some(Value));
	}

	for (Key, Value) in &Platform {
		assert_eq!(Child.get(Key), Some(Value));
	}
}

#[test]
fn Generates_The_Conformance_Extension_Text() {
	use ::Scenario::Fixture::Extension;

	let Manifest: serde_json::Value =
		serde_json::from_str(&Extension::Manifest_Text())
			.expect("manifest JSON parses");

	assert_eq!(Manifest["name"], "land-conformance-extension");

	assert_eq!(Manifest["main"], "./out/extension.js");

	assert_eq!(
		Manifest["contributes"]["commands"][0]["command"],
		"land.conformance.record"
	);

	let Events = Manifest["activationEvents"]
		.as_array()
		.expect("activation events array");

	assert!(Events.iter().any(|Item| Item == "onStartupFinished"));

	assert!(
		Events.iter().any(|Item| Item == "onCommand:land.conformance.record")
	);

	let Module = Extension::MODULE_TEXT;

	assert!(Module.contains("require('vscode')"));

	assert!(Module.contains("registerCommand('land.conformance.record'"));

	assert!(Module.contains("EDIT_MARKER + '\\n'"));

	assert!(Module.contains("showInformationMessage(TOAST_MARKER)"));

	assert!(Module.contains(
		"void vscode.window.showWarningMessage(DIALOG_MARKER, { modal: true })"
	));

	assert!(Module.contains("LAND_CONFORMANCE_EDIT"));

	assert!(Module.contains("LAND_CONFORMANCE_TOAST"));

	assert!(Module.contains("LAND_CONFORMANCE_DIALOG"));

	assert!(!Module.contains("RecordEffect"));
}

#[test]
fn Orders_The_Packaged_Conformance_Scenarios() {
	use ::Scenario::{Builtin, Model::Action};

	let SCM = Builtin::Find("conformance-scm-git-changes")
		.expect("scm scenario parses");

	let SCM_Actions: Vec<&str> =
		SCM.Steps.iter().map(|Step| Step.Action.Label()).collect();

	assert!(SCM_Actions.contains(&"packaged-launch"));

	assert!(!SCM_Actions.contains(&"git-stage"));

	assert!(!SCM_Actions.contains(&"git-unstage"));

	let Stage =
		SCM.Steps.iter().find(|Step| Step.ID == "stage").expect("stage step");

	assert_eq!(Stage.Action, Action::WorkbenchCommand);

	assert_eq!(Stage.Argument("command"), Some("git.stage"));

	assert_eq!(Stage.Argument("scm_path"), Some("src/app.js"));

	assert_eq!(
		SCM.Steps
			.iter()
			.find(|Step| Step.ID == "git-staged")
			.expect("git-staged step")
			.Argument("ready_when"),
		Some("assertions")
	);

	let Roundtrip = Builtin::Find("conformance-extension-roundtrip")
		.expect("roundtrip scenario parses");

	let Roundtrip_Index = |ID: &str| {
		Roundtrip
			.Steps
			.iter()
			.position(|Step| Step.ID == ID)
			.unwrap_or(usize::MAX)
	};

	assert!(
		Roundtrip_Index("fixture-workspace")
			< Roundtrip_Index("extension-fixture")
	);

	assert!(Roundtrip_Index("extension-fixture") < Roundtrip_Index("launch"));

	assert!(
		Roundtrip_Index("launch") < Roundtrip_Index("enable-effects-ledger")
	);

	assert!(
		Roundtrip_Index("enable-effects-ledger") < Roundtrip_Index("trigger")
	);

	assert!(Roundtrip_Index("trigger") < Roundtrip_Index("editors"));

	assert!(Roundtrip_Index("editors") < Roundtrip_Index("dismiss-dialog"));

	assert!(
		Roundtrip_Index("dismiss-dialog") < Roundtrip_Index("mountain-effects")
	);

	let Trigger = Roundtrip
		.Steps
		.iter()
		.find(|Step| Step.ID == "trigger")
		.expect("trigger step");

	assert_eq!(Trigger.Action, Action::WorkbenchCommand);

	assert_eq!(Trigger.Argument("command"), Some("land.conformance.record"));

	let Prettier = Builtin::Find("conformance-prettier-format-once")
		.expect("prettier scenario parses");

	let Prettier_Index = |ID: &str| {
		Prettier
			.Steps
			.iter()
			.position(|Step| Step.ID == ID)
			.unwrap_or(usize::MAX)
	};

	assert!(Prettier_Index("fixture-workspace") < Prettier_Index("launch"));

	assert!(Prettier_Index("launch") < Prettier_Index("open"));

	assert!(Prettier_Index("open") < Prettier_Index("format"));

	assert!(Prettier_Index("format") < Prettier_Index("editors"));

	assert!(Prettier.Steps.iter().any(|Step| {
		Step.Action == Action::Observe
			&& Step.Argument("ready_when") == Some("assertions")
	}));

	assert!(
		Prettier
			.Steps
			.iter()
			.find(|Step| Step.ID == "fixture-workspace")
			.expect("prettier fixture step")
			.Argument("modified_content")
			.unwrap_or("")
			.contains("const  value=1")
	);

	let Terminal = Builtin::Find("conformance-terminal")
		.expect("terminal scenario parses");

	assert_eq!(
		Terminal.Steps.first().map(|Step| Step.Action),
		Some(Action::PackagedLaunch)
	);

	let Terminal_Index = |ID: &str| {
		Terminal
			.Steps
			.iter()
			.position(|Step| Step.ID == ID)
			.unwrap_or(usize::MAX)
	};

	assert!(Terminal_Index("terminal-new") < Terminal_Index("terminal-send"));

	assert!(Terminal_Index("terminal-send") < Terminal_Index("terminal"));

	let Binding = Builtin::Find("conformance-package-binding")
		.expect("binding scenario parses");

	let Binding_Actions: Vec<&str> =
		Binding.Steps.iter().map(|Step| Step.Action.Label()).collect();

	assert!(Binding_Actions.contains(&"packaged-launch"));

	assert!(Binding_Actions.contains(&"package-binding"));

	let Binding_Step = Binding
		.Steps
		.iter()
		.find(|Step| Step.ID == "package-binding")
		.expect("package-binding step");

	assert_eq!(Binding_Step.Action, Action::PackageBinding);

	assert_eq!(Binding_Step.Argument("require_launch"), Some("true"));
}

#[test]
fn Evaluates_Conformance_Invariants() {
	use ::Scenario::Conformance;
	use serde_json::json;

	let mut Observations: BBTreeMap<String, serde_json::Value> =
		BBTreeMap::new();

	Observations.insert(
		String::from("statusbar"),

		json!({
			"entries": [
				{"ariaLabel": "check  Prettier", "ariaLabelNormalized": "check Prettier", "codiconClasses": ["codicon", "codicon-check"], "id": "esbenp.prettier-vscode.prettier.status", "text": "Prettier", "title": null, "visible": true},
				{"ariaLabel": "0 Errors", "ariaLabelNormalized": "0 Errors", "codiconClasses": ["codicon", "codicon-error"], "id": "status.problems", "text": "0 0", "title": "Problems", "visible": true}
			]
		}),
	);

	let Statusbar_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[
			{"id":"prettier.once","kind":"status-item-once","observation":"statusbar","itemId":"prettier.status","text":"Prettier","ariaContains":"check","codiconContains":"codicon-check","requireVisible":true},
			{"id":"duplicates","kind":"statusbar-duplicates-absent","observation":"statusbar"}
		]"#,
	)
	.expect("statusbar invariants parse");

	let Statusbar = Conformance::Outcome::Evaluate_Outcome::Fn(
		&Observations,
		&Statusbar_Rules,
		"test",
		"statusbar",
	);

	assert_eq!(
		Statusbar.Verdict,
		"PASS",
		"{}",
		Conformance::Outcome::Summary_Text::Fn(&Statusbar)
	);

	Observations.insert(
		String::from("statusbar"),

		json!({
			"entries": [
				{"ariaLabel": "check  Prettier", "ariaLabelNormalized": "check Prettier", "codiconClasses": ["codicon-check"], "id": "prettier.status", "text": "Prettier", "title": "Prettier", "visible": true},
				{"ariaLabel": "check  Prettier", "ariaLabelNormalized": "check Prettier", "codiconClasses": ["codicon-check"], "id": "prettier.status", "text": "Prettier", "title": "Prettier", "visible": true}
			]
		}),
	);

	let Duplicate = Conformance::Outcome::Evaluate_Outcome::Fn(
		&Observations,
		&Statusbar_Rules,
		"test",
		"statusbar",
	);

	assert_eq!(Duplicate.Verdict, "FAIL");

	assert!(Duplicate.Results.iter().all(|Item| !Item.Pass));

	// SCM provider uniqueness + exact Git porcelain row multiset.
	Observations.insert(
		String::from("git"),

		json!({
			"porcelain": [
				{"indexStatus": " ", "path": "src/app.js", "worktreeStatus": "M"},
				{"indexStatus": "?", "path": "notes/untracked-note.txt", "worktreeStatus": "?"}
			]
		}),
	);

	Observations.insert(
		String::from("scm"),

		json!({
			"document": {
				"providerRows": 1,
				"rows": [
					{"groupLike": true, "hasResource": false, "name": "Changes", "text": "Changes 2"},
					{"ariaLabel": "app.js, Modified, src/app.js", "groupLike": false, "hasResource": true, "name": "app.js", "text": "app.js M src", "tooltip": "Modified"},
					{"ariaLabel": "untracked-note.txt, Untracked", "groupLike": false, "hasResource": true, "name": "untracked-note.txt", "text": "untracked-note.txt U notes", "tooltip": "Untracked"}
				]
			},
			"domHandleIds": ["scm0"],
			"handleKeys": ["scm0"],
			"providerCount": 1,
			"providerCountContextKey": 1,
			"repositories": [{"handle": "scm0", "id": "scm0", "rootURI": "file:///D:/repo"}],
			"repositoryCount": 1,
			"servicePresent": true
		}),
	);

	let SCM_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[
			{"id":"provider.once","kind":"scm-provider-once","observation":"scm"},
			{"id":"rows.match-git","kind":"scm-rows-match-git","observation":"scm","gitObservation":"git"}
		]"#,
	)
	.expect("scm invariants parse");

	let SCM =
		Conformance::Outcome::Evaluate_Outcome::Fn(&Observations, &SCM_Rules, "test", "scm");

	assert_eq!(SCM.Verdict, "PASS", "{}", Conformance::Outcome::Summary_Text::Fn(&SCM));

	Observations.insert(
		String::from("scm"),

		json!({
			"document": {
				"providerRows": 1,
				"rows": [
					{"groupLike": true, "hasResource": false, "name": "Changes", "text": "Changes 2"},
					{"ariaLabel": "app.js, Modified, src/app.js", "groupLike": false, "hasResource": true, "name": "app.js", "text": "app.js M src", "tooltip": "Modified"},
					{"ariaLabel": "app.js, Modified, src/app.js", "groupLike": false, "hasResource": true, "name": "app.js", "text": "app.js M src", "tooltip": "Modified"},
					{"ariaLabel": "untracked-note.txt, Untracked", "groupLike": false, "hasResource": true, "name": "untracked-note.txt", "text": "untracked-note.txt U notes", "tooltip": "Untracked"}
				]
			},
			"domHandleIds": ["scm0", "scm9"],
			"handleKeys": ["scm0"],
			"providerCount": 2,
			"providerCountContextKey": 1,
			"repositories": [{"handle": "scm0", "id": "scm0", "rootURI": "file:///D:/repo"}],
			"repositoryCount": 1,
			"servicePresent": true
		}),
	);

	let Bad_SCM =
		Conformance::Outcome::Evaluate_Outcome::Fn(&Observations, &SCM_Rules, "test", "scm");

	assert_eq!(Bad_SCM.Verdict, "FAIL");

	assert!(Bad_SCM.Results.iter().all(|Item| !Item.Pass));

	// Edit-once and format-once over inline observations.
	Observations.insert(
		String::from("actual"),
		json!({
			"afterText": "MARKbase\n",
			"afterVersionId": 2,
			"beforeText": "base\n",
			"beforeVersionId": 1,
			"marker": "MARK",
			"settledText": "MARKbase\n",
			"settledVersionId": 2
		}),
	);

	let Edit_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"edit.once","kind":"edit-once","observation":"actual","marker":"MARK","expectedText":"MARKbase\n"}]"#,
	)
	.expect("edit invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Edit_Rules,
			"test",
			"edit"
		)
		.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("actual"),
		json!({
			"afterText": "MARKMARKbase\n",
			"afterVersionId": 3,
			"beforeText": "base\n",
			"beforeVersionId": 1,
			"marker": "MARK",
			"settledText": "MARKMARKbase\n",
			"settledVersionId": 3
		}),
	);

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Edit_Rules,
			"test",
			"edit"
		)
		.Verdict,
		"FAIL"
	);

	Observations.insert(
		String::from("actual"),
		json!({
			"afterVersionId": 5,
			"beforeText": "const  value=1\n",
			"beforeVersionId": 4,
			"formattedText": "const value = 1;\n",
			"prettierStatusItemCount": 1,
			"secondAfterVersionId": 5,
			"secondFormattedText": "const value = 1;\n"
		}),
	);

	let Format_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"format.once","kind":"format-once","observation":"actual","expectedText":"const value = 1;\n"}]"#,
	)
	.expect("format invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Format_Rules,
			"test",
			"format"
		)
		.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("actual"),
		json!({
			"afterVersionId": 5,
			"beforeText": "const  value=1\n",
			"beforeVersionId": 4,
			"formattedText": "const value = 1;\n",
			"prettierStatusItemCount": 2,
			"secondAfterVersionId": 6,
			"secondFormattedText": "const value = 1;\n"
		}),
	);

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Format_Rules,
			"test",
			"format"
		)
		.Verdict,
		"FAIL"
	);

	// One toast / dialog / command per request.
	Observations.insert(
		String::from("notifications"),

		json!({"ledger": [{"message": "LAND_CONFORMANCE_TOAST", "requestId": "r1"}], "toasts": [{"text": "LAND_CONFORMANCE_TOAST done"}]}),
	);

	Observations.insert(
		String::from("dialogs"),

		json!({"dialogCount": 1, "dialogs": [{"text": "LAND_CONFORMANCE_DIALOG", "title": "LAND_CONFORMANCE_DIALOG"}], "ledger": {"count": 1}}),
	);

	Observations.insert(
		String::from("commands"),

		json!({"ledger": [{"command": "land.conformance.record"}], "registeredCommands": ["land.conformance.record"]}),
	);

	let Once_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[
			{"id":"toast.once","kind":"toast-once-per-request","observation":"notifications","messageContains":"LAND_CONFORMANCE_TOAST"},
			{"id":"dialog.once","kind":"dialog-once-per-request","observation":"dialogs","titleContains":"LAND_CONFORMANCE_DIALOG"},
			{"id":"command.once","kind":"command-executed-once","observation":"commands","commandId":"land.conformance.record"}
		]"#,
	)
	.expect("once invariants parse");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Once_Rules,
			"test",
			"once"
		)
		.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("notifications"),

		json!({"ledger": [{"requestId": "r1"}, {"requestId": "r2"}], "toasts": [{"text": "LAND_CONFORMANCE_TOAST one"}, {"text": "LAND_CONFORMANCE_TOAST two"}]}),
	);

	Observations.insert(
		String::from("dialogs"),

		json!({"dialogCount": 2, "dialogs": [{"title": "LAND_CONFORMANCE_DIALOG"}, {"title": "LAND_CONFORMANCE_DIALOG"}], "ledger": {"count": 2}}),
	);

	Observations.insert(
		String::from("commands"),

		json!({"ledger": [{"command": "land.conformance.record"}, {"command": "land.conformance.record"}], "registeredCommands": ["land.conformance.record"]}),
	);

	let Bad_Once = Conformance::Outcome::Evaluate_Outcome::Fn(
		&Observations,
		&Once_Rules,
		"test",
		"once",
	);

	assert_eq!(Bad_Once.Verdict, "FAIL");

	assert!(Bad_Once.Results.iter().all(|Item| !Item.Pass));

	// Language provider registries: unique keys/tuples and one wildcard.
	let mut Registries: serde_json::Map<String, serde_json::Value> =
		serde_json::Map::new();

	for Name in [
		"hoverProvider",
		"completionProvider",
		"definitionProvider",
		"documentSymbolProvider",
		"inlineCompletionsProvider",
		"renameProvider",
		"codeActionProvider",
		"workspaceSymbolProvider",
	] {
		Registries.insert(
			String::from(Name),

			json!({
				"entries": [{"methods": ["provide"], "providerKey": "h1", "selector": "{\"language\":\"*\"}", "selectorMethodKey": "s|provide"}],
				"present": true,
				"providerKeys": ["h1"],
				"selectorMethodKeys": ["s|provide"]
			}),
		);
	}

	Observations.insert(
		String::from("language-providers"),
		json!({"languageFeaturesPresent": true, "registries": Registries}),
	);

	let Language_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"language.unique","kind":"language-providers-unique","observation":"language-providers"}]"#,
	)
	.expect("language invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Language_Rules,
			"test",
			"language"
		)
		.Verdict,
		"PASS"
	);

	Registries.insert(
		String::from("hoverProvider"),

		json!({
			"entries": [{"providerKey": "h1", "selector": "{\"language\":\"*\"}"}, {"providerKey": "h1", "selector": "{\"language\":\"*\"}"}],
			"present": true,
			"providerKeys": ["h1", "h1"],
			"selectorMethodKeys": ["s|provide", "s|provide"]
		}),
	);

	Observations.insert(
		String::from("language-providers"),
		json!({"languageFeaturesPresent": true, "registries": Registries}),
	);

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Language_Rules,
			"test",
			"language"
		)
		.Verdict,
		"FAIL"
	);

	// Extension-host log summary: all failure counts zero and Prettier
	// activated.
	Observations.insert(
		String::from("log"),
		json!({
			"analyzerErrorLineCount": 0,
			"documentRetrievalFailureCount": 0,
			"duplicateRegistrationCount": 0,
			"failedActivationCount": 0,
			"gitErrorLineCount": 0,
			"present": true,
			"prettierActivated": true,
			"prettierErrorLineCount": 0,
			"proposalViolationCount": 0,
			"providerFailedCount": 0,
			"relayTimeoutCount": 0,
			"segmentFound": true
		}),
	);

	let Log_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"log.clean","kind":"extension-host-clean","observation":"log","requirePrettierActivated":true}]"#,
	)
	.expect("log invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(&Observations, &Log_Rules, "test", "log")
			.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("log"),
		json!({
			"analyzerErrorLineCount": 0,
			"documentRetrievalFailureCount": 0,
			"duplicateRegistrationCount": 0,
			"failedActivationCount": 1,
			"gitErrorLineCount": 0,
			"present": true,
			"prettierActivated": true,
			"prettierErrorLineCount": 0,
			"proposalViolationCount": 0,
			"providerFailedCount": 0,
			"relayTimeoutCount": 0,
			"segmentFound": true
		}),
	);

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(&Observations, &Log_Rules, "test", "log")
			.Verdict,
		"FAIL"
	);

	// Git Stage/Unstage round trip against real index observations.
	Observations.insert(
		String::from("stage"),

		json!({"cachedPaths": ["src/app.js"], "porcelain": [{"indexStatus": "M", "path": "src/app.js", "worktreeStatus": " "}]}),
	);

	Observations.insert(
		String::from("unstage"),

		json!({"cachedPaths": [], "porcelain": [{"indexStatus": " ", "path": "src/app.js", "worktreeStatus": "M"}]}),
	);

	let Round_Trip = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"git.roundtrip","kind":"git-action-round-trip","stageObservation":"stage","unstageObservation":"unstage","path":"src/app.js","worktreeStatus":"M"}]"#,
	)
	.expect("round-trip invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Round_Trip,
			"test",
			"git"
		)
		.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("unstage"),

		json!({"cachedPaths": ["src/app.js"], "porcelain": [{"indexStatus": "M", "path": "src/app.js", "worktreeStatus": " "}]}),
	);

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Round_Trip,
			"test",
			"git"
		)
		.Verdict,
		"FAIL"
	);

	// Package binding invariant.
	Observations.insert(
		String::from("package"),

		json!({
			"build": {"declaredExecutableSHA256": "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"},
			"executableExists": true,
			"executableSHA256": "ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789",
			"launchExecuted": false
		}),
	);

	Observations.insert(
		String::from("extension"),

		json!({"directory": "C:\\run\\profile-snapshot\\extensions", "exists": true, "prettierExtensionPresent": true, "prettierExtensionValid": true, "prettierExtensionVersion": "12.4.0"}),
	);

	Observations.insert(
		String::from("planned-run"),
		json!({"effectiveExtensionRoot": "C:\\run\\profile-snapshot\\extensions"}),
	);

	let Binding_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"package.binding","kind":"package-binding","expectedSHA256":"ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789","expectedExtensionRoot":"c:/run/profile-snapshot/extensions","requirePrettier":true,"requireLaunch":false}]"#,
	)
	.expect("binding invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Binding_Rules,
			"test",
			"binding"
		)
		.Verdict,
		"PASS"
	);

	let Bad_Binding_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"package.binding","kind":"package-binding","expectedSHA256":"FFFF","expectedPID":42,"expectedExtensionRoot":"C:\\other","requirePrettier":true,"requireLaunch":true}]"#,
	)
	.expect("bad binding invariant parses");

	let Bad_Binding = Conformance::Outcome::Evaluate_Outcome::Fn(
		&Observations,
		&Bad_Binding_Rules,
		"test",
		"binding",
	);

	assert_eq!(Bad_Binding.Verdict, "FAIL");

	assert!(Bad_Binding.Results[0].Message.contains("expected SHA-256"));

	assert!(Bad_Binding.Results[0].Message.contains("launchExecuted"));

	assert!(Bad_Binding.Results[0].Message.contains("process id"));

	assert!(Bad_Binding.Results[0].Message.contains("extension root"));
}

#[test]
fn Evaluates_Conformance_Effect_And_Exact_Identity_Invariants() {
	use ::Scenario::Conformance;
	use serde_json::json;

	let mut Observations: BBTreeMap<String, serde_json::Value> =
		BBTreeMap::new();

	// Exact normalized accessible name: the canonical fixture passes and a
	// wrong aria label fails even though the visible text is unchanged.
	Observations.insert(
		String::from("statusbar"),
		json!({
			"entries": [{
				"ariaLabel": "check  Prettier",
				"ariaLabelNormalized": "check Prettier",
				"codiconClasses": ["codicon", "codicon-check"],
				"id": "esbenp.prettier-vscode.prettier.status",
				"text": "Prettier",
				"visible": true
			}]
		}),
	);

	let Statusbar_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"prettier.once","kind":"status-item-once","observation":"statusbar","itemId":"prettier.status","text":"Prettier","ariaContains":"check","ariaEquals":"check Prettier","codiconContains":"codicon-check","requireVisible":true}]"#,
	)
	.expect("exact aria invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Statusbar_Rules,
			"test",
			"statusbar"
		)
		.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("statusbar"),
		json!({
			"entries": [{
				"ariaLabel": "Prettier",
				"ariaLabelNormalized": "Prettier",
				"codiconClasses": ["codicon", "codicon-check"],
				"id": "prettier.status",
				"text": "Prettier",
				"visible": true
			}]
		}),
	);

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Statusbar_Rules,
			"test",
			"statusbar"
		)
		.Verdict,
		"FAIL"
	);

	// Exact Git row multiset: duplicate SCM rows fail even when every expected
	// row exists and the provider identity is valid.
	Observations.insert(
		String::from("git"),

		json!({
			"porcelain": [
				{"indexStatus": " ", "path": "src/app.js", "worktreeStatus": "M"},
				{"indexStatus": "?", "path": "notes/untracked-note.txt", "worktreeStatus": "?"}
			]
		}),
	);

	Observations.insert(
		String::from("scm"),

		json!({
			"document": {
				"providerRows": 1,
				"rows": [
					{"groupLike": false, "hasResource": true, "name": "app.js", "text": "app.js M src", "tooltip": "Modified"},
					{"groupLike": false, "hasResource": true, "name": "app.js", "text": "app.js M src", "tooltip": "Modified"},
					{"groupLike": false, "hasResource": true, "name": "untracked-note.txt", "text": "untracked-note.txt U notes", "tooltip": "Untracked"}
				]
			},
			"domHandleIds": ["scm0"],
			"handleKeys": ["scm0"],
			"providerCount": 1,
			"providerCountContextKey": 1,
			"repositories": [{"handle": "scm0", "id": "scm0", "rootURI": "file:///D:/repo"}],
			"repositoryCount": 1,
			"servicePresent": true
		}),
	);

	let Rows_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"rows.match-git","kind":"scm-rows-match-git","observation":"scm","gitObservation":"git"}]"#,
	)
	.expect("row multiset invariant parses");

	let Duplicate_Rows = Conformance::Outcome::Evaluate_Outcome::Fn(
		&Observations,
		&Rows_Rules,
		"test",
		"scm",
	);

	assert_eq!(Duplicate_Rows.Verdict, "FAIL");

	assert!(
		Duplicate_Rows.Results[0].Message.contains("duplicate rows"),
		"{}",
		Duplicate_Rows.Results[0].Message
	);

	// Effect ledger: one applied effect per kind passes, duplicates and
	// non-unit counters fail both invariants.
	Observations.insert(
		String::from("effects"),
		json!({
			"entries": [
				{"id": "edit1", "kind": "EditApplied", "requestId": "r1"},
				{"id": "toast1", "kind": "Toast", "requestId": "r1"}
			],
			"present": true
		}),
	);

	let Effect_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[
			{"id":"edit.once","kind":"effect-once-per-request","observation":"effects","effectKind":"EditApplied","requestId":"r1"},
			{"id":"toast.once","kind":"effect-once-per-request","observation":"effects","effectKind":"Toast","requestId":"r1"},
			{"id":"counters.unique","kind":"effect-counters-unique","observation":"effects"}
		]"#,
	)
	.expect("effect invariants parse");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Observations,
			&Effect_Rules,
			"test",
			"effects"
		)
		.Verdict,
		"PASS"
	);

	Observations.insert(
		String::from("effects"),
		json!({
			"entries": [
				{"id": "edit1", "kind": "EditApplied", "requestId": "r1"},
				{"id": "edit1", "kind": "EditApplied", "requestId": "r1"},
				{"count": 2, "id": "toast1", "kind": "Toast", "requestId": "r1"},
				{"id": "x", "kind": "Unknown", "requestId": "r1"}
			],
			"present": true
		}),
	);

	let Bad_Effects = Conformance::Outcome::Evaluate_Outcome::Fn(
		&Observations,
		&Effect_Rules,
		"test",
		"effects",
	);

	assert_eq!(Bad_Effects.Verdict, "FAIL");

	assert!(Bad_Effects.Results.iter().all(|Item| !Item.Pass));

	assert!(
		Bad_Effects.Results[2].Message.contains("duplicate effect targets")
	);

	assert!(
		Bad_Effects.Results[2].Message.contains("non-unit effect counters")
	);

	assert!(Bad_Effects.Results[2].Message.contains("unknown effect kinds"));

	// Nested `actual` observations let package-binding negative fixtures stay
	// inline without a launch.
	let mut Nested: BBTreeMap<String, serde_json::Value> = BBTreeMap::new();

	Nested.insert(
		String::from("actual"),

		json!({
			"extension": {"directory": "C:\\run\\extensions", "exists": true, "prettierExtensionPresent": true, "prettierExtensionValid": true},
			"package": {
				"build": {"declaredExecutableSHA256": "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"},
				"executableExists": true,
				"executableSHA256": "ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789",
				"launchExecuted": true,
				"processID": 4242
			},
			"planned-run": {"effectiveExtensionRoot": "C:\\run\\extensions"}
		}),
	);

	let Binding_Rules = Conformance::Invariant::Parse_List::Fn(
		r#"[{"id":"package.binding","kind":"package-binding","expectedSHA256":"ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789","expectedPID":4242,"expectedExtensionRoot":"c:/run/extensions","requirePrettier":true,"requireLaunch":true}]"#,
	)
	.expect("nested binding invariant parses");

	assert_eq!(
		Conformance::Outcome::Evaluate_Outcome::Fn(
			&Nested,
			&Binding_Rules,
			"test",
			"binding"
		)
		.Verdict,
		"PASS"
	);
}

#[test]
fn Evaluates_ProductionParity_Binding() {
	use ::Scenario::ProductionParity::Binding;
	use serde_json::json;

	let Package = json!({
		"build": {"declaredExecutableSHA256": "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789"},
		"executableExists": true,
		"executableSHA256": "ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789",
		"launchExecuted": false
	});

	let Extensions = json!({
		"directory": "C:\\extensions",
		"exists": true,
		"prettierExtensionValid": true,
		"prettierExtensionVersion": "12.4.0"
	});

	let Good = Binding::Evaluate(
		&Package,
		&Extensions,
		&Binding::Request {
			Expected_SHA256: Some(String::from(
				"ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789",
			)),
			Expected_PID: Some(42),
			Expected_Extension_Root: Some(String::from("c:/extensions")),
			Require_Prettier: true,
			Require_Launch: false,
			Process_ID: Some(42),
		},
	);

	assert!(Good.Pass, "{:?}", Good.Failed);

	assert_eq!(Good.Value["checks"]["expectedSHA256Matches"]["pass"], true);

	let Bad = Binding::Evaluate(
		&Package,
		&Extensions,
		&Binding::Request {
			Expected_SHA256: Some(String::from("FFFF")),
			Expected_PID: Some(43),
			Expected_Extension_Root: Some(String::from("C:\\other")),
			Require_Prettier: true,
			Require_Launch: true,
			Process_ID: Some(42),
		},
	);

	assert!(!Bad.Pass);

	assert!(Bad.Failed.contains(&String::from("expectedSHA256Matches")));

	assert!(Bad.Failed.contains(&String::from("launchExecuted")));

	assert!(Bad.Failed.contains(&String::from("processIDMatchesExpected")));

	assert!(
		Bad.Failed.contains(&String::from("effectiveExtensionRootMatches"))
	);
}

#[test]
fn Resolves_Versioned_Prettier_Manifest() {
	use ::Scenario::ProductionParity::Read_Extension_Directory;

	let Root = TestSupport::Scratch::Dir::Fn("land-parity-extensions", "tree");

	let Versioned = Root.join("esbenp.prettier-vscode-12.4.0");

	std::fs::create_dir_all(&Versioned)
		.expect("create versioned extension dir");

	std::fs::write(
		Versioned.join("package.json"),
		r#"{"name":"prettier-vscode","publisher":"esbenp","version":"12.4.0"}"#,
	)
	.expect("write versioned manifest");

	let Invalid = Root.join("esbenp.prettier-vscode-9.0.0");

	std::fs::create_dir_all(&Invalid).expect("create invalid extension dir");

	std::fs::write(
		Invalid.join("package.json"),
		r#"{"name":"other","publisher":"x","version":"9.0.0"}"#,
	)
	.expect("write invalid manifest");

	let Evidence = Read_Extension_Directory(&Root);

	assert_eq!(Evidence["prettierExtensionPresent"], true);

	assert_eq!(Evidence["prettierExtensionValid"], true);

	assert_eq!(Evidence["prettierExtensionVersion"], "12.4.0");

	assert_eq!(Evidence["prettierMultipleValid"], false);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Resolves_Extension_Suite_Launch_Arguments() {
	use std::path::{Path, PathBuf};

	use ::Scenario::Runner::ExtensionSuite::{Arguments, Rows, Target_Root};

	let Manifest: serde_json::Value = serde_json::json!({
		"extensions": {
			"suites": [
				{
					"id": "git",
					"launch": {
						"arguments": [
							"Open",
							"--extensionDevelopmentPath",
							"extensions/git",
							"--ExtensionTestsPath",
							"extensions/git/out/test"
						],
						"proposedApi": [],
						"workspaceKind": "temporary"
					}
				},
				{
					"id": "vscode-api-tests/workspace-tests",
					"launch": {
						"arguments": [
							"Open",
							"--extensionDevelopmentPath",
							"extensions/vscode-api-tests",
							"--ExtensionTestsPath",
							"extensions/vscode-api-tests/out/workspace-tests",
							"--Workspace",
							"extensions/vscode-api-tests/testworkspace.code-workspace",
							"--EnableProposedAPI",
							"vscode.vscode-api-tests"
						],
						"proposedApi": ["vscode.vscode-api-tests"],
						"workspaceKind": "workspace"
					}
				}
			]
		}
	});

	let Rows = Rows::Fn(&Manifest, &[]).expect("all suite rows");

	assert_eq!(Rows.len(), 2);

	let Selected = Rows::Fn(
		&Manifest,
		&[String::from("vscode-api-tests/workspace-tests")],
	)
	.expect("filtered suite rows");

	assert_eq!(Selected.len(), 1);

	assert!(Rows::Fn(&Manifest, &[String::from("missing-suite")]).is_err());

	assert!(
		Rows::Fn(&serde_json::json!({}), &[]).is_err(),
		"a manifest without extensions.suites is refused"
	);

	let Target_Root =
		Target_Root::Fn(Path::new("C:/Stage/out/vs/land-test/manifest.json"));

	assert_eq!(Target_Root, PathBuf::from("C:/Stage"));

	let Workspace = PathBuf::from("C:/Run/extensions/git/workspace");

	let User_Data = PathBuf::from("C:/Run/extensions/git/userdata");

	let Git = Arguments::Fn(
		&Rows[0],
		&Target_Root,
		Some(&Workspace),
		Some(&User_Data),
	)
	.expect("git suite arguments");

	let Stage = |Name: &str| Target_Root.join(Name).display().to_string();

	assert_eq!(
		Git,
		vec![
			String::from("Open"),
			String::from("--extensionDevelopmentPath"),
			Stage("extensions/git"),
			String::from("--ExtensionTestsPath"),
			Stage("extensions/git/out/test"),
			String::from("--Folder"),
			Workspace.display().to_string(),
			String::from("--user-data-dir"),
			User_Data.display().to_string(),
		]
	);

	assert!(
		Arguments::Fn(&Rows[0], &Target_Root, None, None).is_err(),
		"a temporary workspace suite needs a workspace folder"
	);

	let Workspace_Arguments = Arguments::Fn(&Rows[1], &Target_Root, None, None)
		.expect("workspace suite arguments");

	assert_eq!(
		Workspace_Arguments,
		vec![
			String::from("Open"),
			String::from("--extensionDevelopmentPath"),
			Stage("extensions/vscode-api-tests"),
			String::from("--ExtensionTestsPath"),
			Stage("extensions/vscode-api-tests/out/workspace-tests"),
			String::from("--Workspace"),
			Stage("extensions/vscode-api-tests/testworkspace.code-workspace"),
			String::from("--EnableProposedAPI"),
			String::from("vscode.vscode-api-tests"),
		]
	);

	assert!(
		Arguments::Fn(
			&serde_json::json!({ "id": "x" }),
			&Target_Root,
			None,
			None
		)
		.is_err(),
		"a suite row without a launch contract is refused, never a silent no-op"
	);
}

use bbtree::unsync::BBTreeMap;
