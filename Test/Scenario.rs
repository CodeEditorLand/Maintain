//! # LibraryMaintain::Test::Scenario: selftests of the Rust scenario runner core
//!
//! ## Contract
//!
//! - `Parses_Every_Builtin_Scenario`: every embedded TOML definition parses
//!   through `Test::Scenario::Builtin::All`, keeps its schema identifier and
//!   has a non-empty step list.
//! - `Emits_The_Scenario_Schema_Artifact`: `Schema::JSON` emits the
//!   `land.scenario-runner.schema/1` JSON Schema with the closed action
//!   vocabulary.
//! - `Runs_The_No_Launch_Selftest_Scenario`: `Runner::Run("runner-selftest")`
//!   passes three steps, skips one and finalizes a `PASS` report with the
//!   external `land.scenario-runner.report/1` schema.
//! - `Parses_The_Last_Run_Segment`: the segment parser takes the last host
//!   start, counts failed activations, proposal violations and git errors and
//!   ignores an earlier run.
//! - `Builds_And_Validates_The_Parity_Environment`: the launch-environment
//!   contract accepts snapshot/live environments and refuses forbidden keys.
//! - `MUST` stay no-launch: every test runs in-process without starting a
//!   process, opening a socket or writing a report file.
//!
//! ## Limits
//!
//! - Covers the schema, the declarative executor, the pure log parser and the
//!   launch-environment contract; adapters are covered by the external
//!   extracted parity harness until the build hold is lifted.

#[test]
fn Parses_Every_Builtin_Scenario() {
	let All = LibraryMaintain::Test::Scenario::Builtin::All()
		.expect("every built-in scenario parses");

	assert_eq!(All.len(), 3);

	let Identifiers:Vec<&str> =
		All.iter().map(|Value| Value.ID.as_str()).collect();

	assert!(Identifiers.contains(&"production-parity-plan"));

	assert!(Identifiers.contains(&"runtime-probe-attach"));

	assert!(Identifiers.contains(&"runner-selftest"));

	for Value in &All {
		assert_eq!(
			Value.Schema,
			LibraryMaintain::Test::Scenario::Model::SCENARIO_SCHEMA
		);

		assert!(!Value.Steps.is_empty());

		assert!(Value.Report_Title().len() > 0);
	}
}

#[test]
fn Emits_The_Scenario_Schema_Artifact() {
	let Text = LibraryMaintain::Test::Scenario::Schema::JSON();

	let Value:serde_json::Value =
		serde_json::from_str(&Text).expect("schema JSON parses");

	assert_eq!(Value["$id"], "land.scenario-runner.schema/1");

	let Actions = Value["properties"]["Steps"]["items"]["properties"]["Action"]
		["enum"]
		.as_array()
		.expect("action enum");

	assert!(Actions.iter().any(|Value| Value == "parity-report"));

	assert!(Actions.iter().any(|Value| Value == "log-analyze"));

	assert!(Actions.iter().any(|Value| Value == "cdp-evaluate"));
}

#[test]
fn Runs_The_No_Launch_Selftest_Scenario() {
	let Root = std::env::temp_dir().join("land-scenario-runner-selftest");

	let Overrides:BTreeMap<String, String> = BTreeMap::new();

	let Result = LibraryMaintain::Test::Scenario::Runner::Run(
		&Root,
		"runner-selftest",
		false,
		&Overrides,
	)
	.expect("runner-selftest runs");

	assert_eq!(
		Result.Report.Verdict,
		LibraryMaintain::Test::Scenario::Report::Verdict::Pass
	);

	assert_eq!(Result.Report.Summary.Total, 4);

	assert_eq!(Result.Report.Summary.Passed, 3);

	assert_eq!(Result.Report.Summary.Skipped, 1);

	assert_eq!(Result.Report.Summary.Failed, 0);

	assert_eq!(Result.Report.Schema, "land.scenario-runner.report/1");

	let Markdown =
		LibraryMaintain::Test::Scenario::Report::Markdown(&Result.Report);

	assert!(Markdown.contains("# Scenario report"));

	assert!(Markdown.contains("| skipped | SKIP |"));
}

#[test]
fn Parses_The_Last_Run_Segment() {
	let Text = concat!(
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
	);

	let Segment =
		LibraryMaintain::Test::Scenario::Log::Segment::Parse(Text, 40);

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
fn Builds_And_Validates_The_Parity_Environment() {
	use LibraryMaintain::Test::Scenario::ProductionParity::Environment;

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

	let mut Forbidden:BTreeMap<String, String> = BTreeMap::new();

	Forbidden.insert(String::from("Open"), String::from("C:\\w"));

	Forbidden.insert(String::from("Smoke"), String::from("1"));

	let Gate = Environment::Validate(&Forbidden, "snapshot");

	assert!(!Gate.Pass);

	assert!(Gate.Failed.contains(&String::from("noSyntheticSmokeDriver")));

	assert!(Gate.Failed.contains(&String::from("noForbiddenKeys")));
}

use std::collections::BTreeMap;
