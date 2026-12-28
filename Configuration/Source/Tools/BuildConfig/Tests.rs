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

#[test]
fn ConfigProfileJobsAndLtoAreReported() {

	let Root = std::env::temp_dir()
		.join(format!("land-build-config-test-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join(".cargo"))
		.expect("cargo config directory");

	std::fs::write(
		Root.join(".cargo/config.toml"),

		"[build]\ntarget-dir = \"Target\"\njobs = 8\n\n\
		 [profile.dev.package.\"*\"]\nincremental = false\n\n\
		 [profile.release]\nlto = true\n",
	)
	.expect("write config fixture");

	std::fs::write(
		Root.join("Cargo.toml"),

		"[profile.release]\nlto = false\ncodegen-units = 1\npanic = \
		 \"abort\"\nstrip = true\n",
	)
	.expect("write manifest fixture");

	let Report = Check(&Root);

	let Failed:Vec<&str> = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == crate::Validate::Report::Level::Error)
		.map(|Each| Each.Check.as_str())
		.collect();

	for Expected in [
		".cargo/config.toml defines no [profile.release] table",

		".cargo/config.toml defines no lto setting",

		".cargo/config.toml leaves [build] jobs unset (Cargo auto-detects logical CPUs)",
	] {
		assert!(
			Failed.contains(&Expected),

			"missing `{Expected}` in {Failed:?}"
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}
