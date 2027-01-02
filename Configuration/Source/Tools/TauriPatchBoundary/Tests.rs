//! # Tools::TauriPatchBoundary::Tests: the repository passes the Tauri patch-boundary check
//!
//! Unit tests for `Tools::TauriPatchBoundary`.

use std::path::{Path, PathBuf};

use super::Check;

fn RepoRoot() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.ancestors()
		.find(|Each| Each.join("pnpm-workspace.yaml").is_file())
		.expect("workspace root above the Maintain manifest")
		.to_path_buf()
}

#[test]
fn RepositoryPatchBoundaryPasses() {
	let Report = Check(&RepoRoot());

	let Failures = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect::<Vec<_>>();

	assert!(
		Failures.is_empty(),
		"Tauri patch boundary checks failed: {Failures:?}"
	);

	let Passed = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Pass)
		.count();

	assert!(Passed >= 40, "expected the ported checks, got {Passed}");
}
