//! # ToolsCore::TauriScripts::Tests: unit tests for Tauri script template substitution and OXC parse diagnostics
//!
//! Unit tests for `ToolsCore::TauriScripts`: template substitution and OXC
//! parse diagnostics (the runtime transport harness stays a minimal Node test).

use std::path::{Path, PathBuf};

use super::{Check, SubstituteIPCTemplate};

fn RepoRoot() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.ancestors()
		.find(|Each| Each.join("pnpm-workspace.yaml").is_file())
		.expect("workspace root above the Maintain manifest")
		.to_path_buf()
}

#[test]
fn SubstituteIPCTemplateReplacesEveryPlaceholderOnce() {
	let Template = [
		"__RAW_process_ipc_message_fn__",
		"__TEMPLATE_invoke_key__",
		"__TEMPLATE_os_name__",
		"__TEMPLATE_fetch_channel_data_command__",
	]
	.join("\n");

	let Output = SubstituteIPCTemplate(&Template, "function process() {}");

	assert!(Output.contains("function process() {}"));

	assert!(Output.contains("\"invoke-key\""));

	assert!(Output.contains("\"windows\""));

	assert!(Output.contains("\"plugin:__TAURI_CHANNEL__|fetch\""));

	assert!(!Output.contains("__RAW_process_ipc_message_fn__"));

	assert!(!Output.contains("__TEMPLATE_invoke_key__"));

	assert!(!Output.contains("__TEMPLATE_os_name__"));

	assert!(!Output.contains("__TEMPLATE_fetch_channel_data_command__"));
}

#[test]
fn ParsesValidJavaScriptAndRejectsSyntaxErrors() {
	let mut Report = ::ValidateModel::Report::Report::New("fixture");

	super::ParseCheck(&mut Report, "valid.js", "const answer = 42;");

	assert_eq!(Report.Results.len(), 1);

	assert_eq!(Report.Results[0].Level, ::ValidateModel::Report::Level::Pass);

	let mut Report = ::ValidateModel::Report::Report::New("fixture");

	super::ParseCheck(&mut Report, "invalid.js", "const = ;");

	assert_eq!(Report.Results.len(), 1);

	assert_eq!(Report.Results[0].Level, ::ValidateModel::Report::Level::Error);
}

#[test]
fn RepositoryTauriScriptsPassEveryStaticCheck() {
	let Report = Check(&RepoRoot());

	let Failures = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect::<Vec<_>>();

	assert!(Failures.is_empty(), "Tauri script checks failed: {Failures:?}");

	assert!(Report.Results.len() > 10);
}
