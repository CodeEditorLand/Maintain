//! # ToolsCore::TauriGlobalAPI::Tests: unit tests for the lazy Tauri global API policy
//!
//! Unit tests for `ToolsCore::TauriGlobalAPI`.

use std::path::{Path, PathBuf};

use super::{Check, Walk};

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

#[test]
fn WalkUsesSharedRuntimeSourceSuffixPolicy() {
	let Root = TestSupport::Scratch::Dir::Fn("land-tauri-global-api", "walk");

	std::fs::create_dir_all(Root.join("nested")).expect("mkdir");

	for Name in [
		"a.ts", "b.tsx", "c.js", "d.jsx", "e.mjs", "f.cjs", "g.astro",
		"nested/h.ts",
	] {
		std::fs::write(Root.join(Name), "x").expect("write included fixture");
	}

	for Name in [
		"skip.d.ts", "no.mts", "no.cts", "no.vue", "no.html", "no.rs",
	] {
		std::fs::write(Root.join(Name), "x").expect("write excluded fixture");
	}

	let mut Found = Vec::new();

	Walk(&Root, &mut Found);

	let mut Names: Vec<String> = Found
		.iter()
		.filter_map(|Path| {
			Path.strip_prefix(&Root)
				.ok()
				.map(|Relative| Relative.to_string_lossy().replace('\\', "/"))
		})
		.collect();

	Names.sort();

	assert_eq!(
		Names,
		vec![
			"a.ts", "b.tsx", "c.js", "d.jsx", "e.mjs", "f.cjs", "g.astro",
			"nested/h.ts",
		]
		.into_iter()
		.map(String::from)
		.collect::<Vec<_>>()
	);

	TestSupport::Scratch::Clean::Fn(&Root);
}
