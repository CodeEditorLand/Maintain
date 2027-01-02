//! # Test::Scenario::Builtin::Parses_Every_Builtin_Scenario: every embedded TOML definition parses through Scenario Builtin All, keeps its schema identifier and has a non-empty step list.

/// Every embedded TOML definition parses through Scenario Builtin All, keeps its schema identifier and has a non-empty step list.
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
