//! # Boundary::Test_Path: the one canonical test-path predicate for first-party source scans
//!
//! ## Contract
//!
//! - `Fn(Relative) -> bool`: whether a `/`-separated repository-relative path
//!   is test-only: any path segment is a test directory (`Test`, `Tests`,
//!   `test`, `tests`, `__tests__`, `TestHarness`, `TrackTest`, `Fixture`,
//!   `Fixtures`, `fixture`, `fixtures`, `testdata`) or the final file name
//!   passes `File_Name`.
//! - `File_Name(Name) -> bool`: case-insensitive test/declaration file name:
//!   TypeScript/JavaScript `.d.ts`, the `.test.`/`.spec.` variants
//!   (`.ts`, `.tsx`, `.js`, `.mjs`, `.cjs`), `test.`/`test_`/`test-`
//!   prefixes, exact `test.ts`/`tests.ts`/`test.js`/`tests.js`; Rust stems
//!   `test`, `tests`, `*_test`, `*_tests`, `*.test`, `*.tests`, `*-test`,
//!   `*-tests`.
//! - `MUST` be the single owner of the plural `Tests/` directory exclusion used
//!   by the Maintain validators and the Boundary Element walk; each caller
//!   keeps its non-test ignore directories and applies `Fn` to the
//!   repository-relative path after the walk.
//! - `File_Name` is the same canonical predicate for walks that filter by file
//!   name through `Walk_Options::Ignore_File`.
//!
//! ## Limits
//!
//! - Path text only; no filesystem probe, symlink or workspace exclusion
//!   knowledge.
//! - A test fixture directory without a test name is not recognized; callers
//!   that scan only production files must still exclude their non-test
//!   generated/build/documentation directories.

/// Whether a repository-relative path is test-only.
pub fn Fn(Relative: &str) -> bool {
	const Directories: &[&str] = &[
		"Test", "Tests", "test", "tests", "__tests__", "TestHarness",
		"TrackTest", "Harness", "__fixtures__", "Fixture", "Fixtures", "fixture",
		"fixtures", "testdata",
	];

	if Relative
		.split('/')
		.any(|Segment| Directories.contains(&Segment))
	{
		return true;
	}

	File_Name(Relative.rsplit('/').next().unwrap_or(Relative))
}

/// Whether one file name is a test or declaration file.
pub fn File_Name(Name: &str) -> bool {
	let Lower = Name.to_ascii_lowercase();

	if Lower.ends_with(".d.ts") {
		return true;
	}

	for Suffix in [
		".test.ts",
		".spec.ts",
		".test.tsx",
		".spec.tsx",
		".test.js",
		".spec.js",
		".test.mjs",
		".spec.mjs",
		".test.cjs",
		".spec.cjs",
	] {
		if Lower.ends_with(Suffix) {
			return true;
		}
	}

	if Lower.starts_with("test.")
		|| Lower.starts_with("test_")
		|| Lower.starts_with("test-")
	{
		return true;
	}

	if matches!(Lower.as_str(), "test.ts" | "tests.ts" | "test.js" | "tests.js")
	{
		return true;
	}

	if !Lower.ends_with(".rs") {
		return false;
	}

	let Stem = &Lower[..Lower.len() - 3];

	Stem == "test"
		|| Stem == "tests"
		|| Stem.ends_with("_test")
		|| Stem.ends_with("_tests")
		|| Stem.ends_with(".test")
		|| Stem.ends_with(".tests")
		|| Stem.ends_with("-test")
		|| Stem.ends_with("-tests")
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RecognizesPluralTestsDirectoryAndTestFileNames() {
		assert!(Fn("Element/Maintain/Configuration/Source/TauriSurface/Tests.rs"));
		assert!(Fn("Element/Maintain/Configuration/Source/Tools/Tests/Handler.rs"));
		assert!(Fn("Element/Maintain/Configuration/Source/Tools/Test/Handler.rs"));
		assert!(Fn("Element/Sky/Test/EditorBridge.test.ts"));
		assert!(Fn("Element/Common/Function/test.helper.ts"));
		assert!(Fn("Element/Common/TypeScript/StateAuthority.d.ts"));
		assert!(Fn("Element/Maintain/Configuration/Source/Validation/Handler_Test.rs"));
		assert!(!Fn("Element/Maintain/Configuration/Source/Tools/TauriSurface.rs"));
		assert!(!Fn("Element/Common/TypeScript/Function/SessionScope.ts"));
	}
}
