//! # Test::Scenario::Schema::Emits_The_Scenario_Schema_Artifact: Schema JSON emits the land.scenario-runner.schema/1 JSON Schema with the closed action vocabulary.

/// Schema JSON emits the land.scenario-runner.schema/1 JSON Schema with the closed action vocabulary.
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
