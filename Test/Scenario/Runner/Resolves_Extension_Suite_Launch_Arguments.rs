//! # Test::Scenario::Runner::Resolves_Extension_Suite_Launch_Arguments: the manifest extensions.suites launch rows resolve into packaged app argv with relative paths anchored, a temporary workspace folder and run-scoped user-data-dir, and a missing launch contract is refused.

/// The manifest extensions.suites launch rows resolve into packaged app argv with relative paths anchored, a temporary workspace folder and run-scoped user-data-dir, and a missing launch contract is refused.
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
