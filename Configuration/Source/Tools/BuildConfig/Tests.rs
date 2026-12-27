//! Unit tests for `Tools::BuildConfig`.

use std::path::{Path, PathBuf};

use super::{Check, ContainsKey};

fn RepoRoot() -> PathBuf {
	Path::new(env!("CARGO_MANIFEST_DIR"))
		.ancestors()
		.find(|Each| Each.join("pnpm-workspace.yaml").is_file())
		.expect("workspace root above the Maintain manifest")
		.to_path_buf()
}

#[test]
fn ContainsKeyFindsNestedLtoSettings() {
	let Value:toml::Value = toml::from_str("[profile.release]\nlto = true\n")
		.expect("parse fixture");

	assert!(ContainsKey(&Value, "lto"));

	let Value:toml::Value =
		toml::from_str("[build]\njobs = 4\n").expect("parse fixture");

	assert!(!ContainsKey(&Value, "lto"));
}

#[test]
fn RepositoryBuildConfigPasses() {
	let Report = Check(&RepoRoot());

	let Failures = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == crate::Validate::Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect::<Vec<_>>();

	assert!(Failures.is_empty(), "build config checks failed: {Failures:?}");

	let Passed = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == crate::Validate::Report::Level::Pass)
		.count();

	assert!(Passed >= 15, "expected the ported checks, got {Passed}");
}
