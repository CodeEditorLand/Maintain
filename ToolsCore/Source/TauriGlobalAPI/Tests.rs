//! # ToolsCore::TauriGlobalAPI::Tests: unit tests for the lazy Tauri global API policy
//!
//! Unit tests for `ToolsCore::TauriGlobalAPI`.

use std::path::{Path, PathBuf};

use super::Check;

fn RepoRoot() -> PathBuf {
	Hosted::Workspace::Root::Walk(Path::new(env!("CARGO_MANIFEST_DIR")))
		.expect("workspace root above the Maintain manifest")
}

#[test]
fn RepositoryGlobalAPIPolicyPasses() {
	let Report = Check(&RepoRoot());

	let Failures = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect::<Vec<_>>();

	assert!(
		Failures.is_empty(),
		"Tauri global API checks failed: {Failures:?}"
	);

	let Passed = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Pass)
		.count();

	assert!(Passed >= 20, "expected the ported checks, got {Passed}");

	let Eager = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Info)
		.count();

	assert!(Eager >= 4, "expected eager payload info lines, got {Eager}");
}
