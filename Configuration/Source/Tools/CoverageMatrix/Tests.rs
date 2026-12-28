//! Unit tests for `Tools::CoverageMatrix`.

use std::path::{Path, PathBuf};

use super::{Check, Evaluate, Run};

const FIXTURE:&str = "# Coverage\n\n## Legend\n\n| Status | Meaning |\n| --- | --- |\n| Working | works |\n| Partial | partial |\n| Working (limits) | limits |\n| Working (always undefined) | folded |\n\n## 1. Operations\n\n### Alpha\u{2001}Group\n\n| Operation | Primary | Status |\n| --- | --- | --- |\n| `a.one` | x | Working |\n| `a.two` | x | Working (limits) |\n\n### Beta\n\n| Operation | Primary | Status |\n| --- | --- | --- |\n| `b.one` | x | Partial |\n\n## Coverage summary\n\nSummary: 3 operations.\n\n| Status | Operations |\n| --- | --- |\n| Working | 1 |\n| Partial | 1 |\n| Working (limits) | 1 |\n\n| Namespace group | Operations | Working | Working (limits) | Partial |\n| --- | --- | --- | --- | --- |\n| Alpha | 2 | 1 | 1 | 0 |\n| Beta | 1 | 0 | 0 | 1 |\n";

fn TempDirectory(Name:&str) -> PathBuf {

	let Stamp = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Each| Each.as_nanos())
		.unwrap_or(0);

	let Directory = std::env::temp_dir().join(format!(
		"land-coverage-matrix-{Name}-{}-{Stamp}",

		std::process::id()
	));

	std::fs::create_dir_all(&Directory).expect("create temp directory");

	Directory
}

#[test]
fn ConsistentFixtureHasNoErrorsOrDrifts() {

	let Directory = TempDirectory("consistent");

	let Path = Directory.join("Matrix.md");

	std::fs::write(&Path, FIXTURE).expect("write fixture");

	let Evaluation = Evaluate(&Path);

	assert!(Evaluation.Errors.is_empty(), "{:?}", Evaluation.Errors);

	assert!(Evaluation.Drifts.is_empty(), "{:?}", Evaluation.Drifts);

	assert_eq!(Evaluation.Total, 3);

	assert_eq!(Evaluation.Groups.len(), 2);

	assert_eq!(Evaluation.Groups[0].Display, "Alpha");

	let _ = std::fs::remove_dir_all(&Directory);
}

#[test]
fn DriftIsDetectedAndFixedOnlyInDerivedTables() {

	let Directory = TempDirectory("drift");

	let Path = Directory.join("Matrix.md");

	let Drifted = FIXTURE.replace(
		"| `a.two` | x | Working (limits) |",

		"| `a.two` | x | Working |",
	);

	std::fs::write(&Path, &Drifted).expect("write drifted fixture");

	let Before = Evaluate(&Path);

	assert!(!Before.Drifts.is_empty());

	let Code = Run(&Directory, Some(Path.clone()), true);

	assert_eq!(Code, 0);

	let After = Evaluate(&Path);

	assert!(After.Errors.is_empty(), "{:?}", After.Errors);

	assert!(After.Drifts.is_empty(), "{:?}", After.Drifts);

	let Fixed = std::fs::read_to_string(&Path).expect("read fixed");

	assert!(Fixed.contains("| Alpha | 2 | 2 | 0 | 0 |"));

	assert!(Fixed.contains("| Working | 2 |"));

	assert!(Fixed.contains("Summary: 3 operations."));

	let _ = std::fs::remove_dir_all(&Directory);
}

#[test]
fn DuplicateOperationIsAStructuralError() {

	let Directory = TempDirectory("duplicate");

	let Path = Directory.join("Matrix.md");

	let Duplicated = FIXTURE.replace(
		"| `b.one` | x | Partial |",

		"| `b.one` | x | Partial |\n| `b.one` | x | Partial |",
	);

	std::fs::write(&Path, &Duplicated).expect("write fixture");

	let Evaluation = Evaluate(&Path);

	assert!(
		Evaluation
			.Errors
			.iter()
			.any(|Each| Each.contains("duplicate operation `b.one`"))
	);

	let _ = std::fs::remove_dir_all(&Directory);
}

#[test]
fn RepositoryCoverageMatrixIsConsistent() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.ancestors()
		.find(|Each| Each.join("pnpm-workspace.yaml").is_file())
		.expect("workspace root above the Maintain manifest")
		.to_path_buf();

	let Report = Check(&Root);

	let Failures = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == crate::Validate::Report::Level::Error)
		.map(|Each| Each.Check.clone())
		.collect::<Vec<_>>();

	assert!(Failures.is_empty(), "coverage matrix drift: {Failures:?}");
}
