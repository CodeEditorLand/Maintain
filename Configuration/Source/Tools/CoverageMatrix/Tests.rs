//! Unit tests for `Tools::CoverageMatrix`.

use std::path::{Path, PathBuf};

use super::{Check, Evaluate, Expected_Input_Digest, Run, Verify_Path};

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

	std::fs::write(
		&Path,
		&FIXTURE.replace(
			"| `a.two` | x | Working (limits) |",
			"| `a.two` | x | Working |",
		),
	)
	.expect("write drifted fixture");

	assert!(!Evaluate(&Path).Drifts.is_empty());

	assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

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

	std::fs::write(
		&Path,
		&FIXTURE.replace(
			"| `b.one` | x | Partial |",
			"| `b.one` | x | Partial |\n| `b.one` | x | Partial |",
		),
	)
	.expect("write fixture");

	assert!(
		Evaluate(&Path)
			.Errors
			.iter()
			.any(|Each| Each.contains("duplicate operation `b.one`"))
	);

	let _ = std::fs::remove_dir_all(&Directory);
}

#[test]
fn FixCacheSkipsUnchangedAndRepairsChangedDerivedTables() {
	let Directory = TempDirectory("fix-cache");

	let Path = Directory.join("Matrix.md");

	let Drifted = FIXTURE.replace(
		"| `a.two` | x | Working (limits) |",
		"| `a.two` | x | Working |",
	);

	std::fs::write(&Path, &Drifted).expect("write drifted fixture");

	assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

	let Fixed = std::fs::read_to_string(&Path).expect("read fixed");

	let Modified_At = std::fs::metadata(&Path)
		.and_then(|Each| Each.modified())
		.expect("fixed metadata");

	assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

	assert_eq!(std::fs::read_to_string(&Path).expect("read warm"), Fixed);

	assert_eq!(
		std::fs::metadata(&Path)
			.and_then(|Each| Each.modified())
			.expect("warm metadata"),
		Modified_At,
		"a cached --Fix run does not rewrite the matrix"
	);

	let Warm = Evaluate(&Path);

	assert!(Warm.Errors.is_empty(), "{:?}", Warm.Errors);

	assert!(Warm.Drifts.is_empty(), "{:?}", Warm.Drifts);

	assert_eq!(Warm.Total, 3, "derived operation count is preserved");

	assert_eq!(Warm.Groups.len(), 2, "namespace groups are preserved");

	assert_eq!(Verify_Path(&Path).expect("verified path"), (3, 2));

	let Tampered = Fixed.replacen(
		"| Alpha | 2 | 2 | 0 | 0 |",
		"| Alpha | 2 | 1 | 1 | 0 |",
		1,
	);

	assert_ne!(Tampered, Fixed);

	std::fs::write(&Path, &Tampered).expect("write tampered derived table");

	assert!(Verify_Path(&Path).is_err(), "drifted counts are refused");

	assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

	assert_eq!(std::fs::read_to_string(&Path).expect("read repaired"), Fixed);

	let Drifted_Again = Fixed.replacen(
		"| Alpha | 2 | 2 | 0 | 0 |",
		"| Alpha | 2 | 1 | 1 | 0 |",
		1,
	);

	std::fs::write(&Path, &Drifted_Again).expect("write drift for non-fix");

	assert_eq!(Run(&Directory, Some(Path.clone()), false), 1);

	assert_eq!(
		std::fs::read_to_string(&Path).expect("non-fix kept"),
		Drifted_Again
	);

	assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

	assert_eq!(std::fs::read_to_string(&Path).expect("refixed"), Fixed);

	if Hosted::Cache::Enabled::Fn() {
		let Metadata =
			Directory.join("Element/Maintain/GeneratorRegistry/Source/Library.rs");

		std::fs::create_dir_all(Metadata.parent().expect("metadata parent"))
			.expect("create metadata directory");

		std::fs::write(&Metadata, "one\n").expect("write metadata");

		let Input = |Directory:&Path| -> String {
			let Entry = Hosted::Stage::Cache::Manager_Of(Directory)
				.Entries()
				.into_iter()
				.find(|Each| {
					Each.Namespace == "maintain-coverage-matrix"
						&& Each.Name == "fix"
				})
				.expect("Fix marker");

			let Marker:Hosted::Stage::Cache::Marker =
				serde_json::from_value(Entry.Payload).expect("Fix marker payload");

			Marker.Input_Digest
		};

		assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

		let Before = Input(&Directory);

		std::fs::write(&Metadata, "two\n").expect("rewrite metadata");

		assert_eq!(Run(&Directory, Some(Path.clone()), true), 0);

		let After = Input(&Directory);

		assert_ne!(After, Before, "metadata change invalidates the Fix cache");

		assert_eq!(
			After,
			Expected_Input_Digest(&Directory, &Path).expect("expected digest")
		);

		assert!(
			Hosted::Stage::Cache::Manager_Of(&Directory)
				.Entries()
				.iter()
				.any(|Each| {
					Each.Namespace == "maintain-coverage-matrix"
						&& Each.Name == "fix"
				}),
			"Fix records its semantic stage marker"
		);
	}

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
		.filter(|Each| Each.Level == ::ValidateModel::Report::Level::Error)
		.map(|Each| Each.Check.clone())
		.collect::<Vec<_>>();

	assert!(Failures.is_empty(), "coverage matrix drift: {Failures:?}");
}
