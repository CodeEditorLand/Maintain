//! # Test::Scenario::Conformance::Generates_The_Conformance_Extension_Text: the conformance extension fixture manifest and text carry the expected name and files.

/// The conformance extension fixture manifest and text carry the expected name and files.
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
