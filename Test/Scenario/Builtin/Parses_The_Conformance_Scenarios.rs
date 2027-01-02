//! # Test::Scenario::Builtin::Parses_The_Conformance_Scenarios: every packaged conformance definition parses through Schema Parse and uses only declared actions and arguments.

/// Every packaged conformance definition parses through Schema Parse and uses only declared actions and arguments.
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
