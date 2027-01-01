//! Unit tests for `ToolsCore::CoverageMatrix`.
//!
//! ## Contract
//!
//! - Structural negative controls: a missing table-of-contents anchor, a
//!   truncated body (missing sections or link definitions) are loud errors.
//! - A missing knowledge store is a loud error naming the store; an absent
//!   store never yields an empty consistent matrix.
//! - Renderer behavior: aligned Markdown table columns.
//!
//! ## Limits
//!
//! - The full row rendering needs the derived store and is exercised by
//!   `Maintain Tools CoverageMatrix --Fix`/`maintain Validate --Only
//!   coverage-matrix`; these tests protect the structural and renderer
//!   machinery only.

use std::path::PathBuf;

use super::{Evaluate, Evaluate_At, Generator, Render, Sections, Verify_Path};

fn TempDirectory(Name:&str) -> PathBuf {
	static Next:std::sync::atomic::AtomicUsize =
		std::sync::atomic::AtomicUsize::new(0);

	TestSupport::Scratch::Dir::Fn(
		"land-coverage-matrix",

		&format!(
			"{Name}-{}",
			Next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
		),
	)
}

fn Structural_Fixture() -> String {
	let mut Text = String::from("# Coverage\n\n## Table of Contents\n\n");

	Text.push_str("1. [Legend](#legend)\n\n");

	for Heading in Sections {
		Text.push_str(Heading);

		Text.push_str("\n\n");
	}

	for Element in Render::Elements {
		Text.push_str(&format!(
			"[{Element}]: https://github.com/CodeEditorLand/{Element}\n"
		));
	}

	Text
}

#[test]
fn StructuralFixturePassesWithoutAStore() {
	let Directory = TempDirectory("structural");

	let Path = Directory.join("Matrix.md");

	std::fs::write(&Path, Structural_Fixture()).expect("write fixture");

	let Evaluation = Evaluate(&Path);

	assert!(Evaluation.Errors.is_empty(), "{:?}", Evaluation.Errors);

	assert!(Evaluation.Drifts.is_empty(), "{:?}", Evaluation.Drifts);

	assert_eq!(Verify_Path(&Path).expect("structural verify"), (0, 0));

	TestSupport::Scratch::Clean::Fn(&Directory);
}

#[test]
fn MissingAnchorIsAStructuralError() {
	let Directory = TempDirectory("anchor");

	let Path = Directory.join("Matrix.md");

	std::fs::write(&Path, "# Coverage\n\n## Legend\n").expect("write");

	let Evaluation = Evaluate(&Path);

	assert!(
		Evaluation
			.Errors
			.iter()
			.any(|Each| Each.contains("## Table of Contents")),
		"{:?}",
		Evaluation.Errors
	);

	TestSupport::Scratch::Clean::Fn(&Directory);
}

#[test]
fn TruncatedDocumentReportsMissingSectionsAndLinkDefinitions() {
	let Directory = TempDirectory("truncated");

	let Path = Directory.join("Matrix.md");

	std::fs::write(
		&Path,
		"# Coverage\n\n## Table of Contents\n\n1. [Legend](#legend)\n",
	)
	.expect("write");

	let Evaluation = Evaluate(&Path);

	assert!(
		Evaluation
			.Errors
			.iter()
			.any(|Each| Each.contains("missing section `## Legend`")),
		"{:?}",
		Evaluation.Errors
	);

	assert!(
		Evaluation
			.Errors
			.iter()
			.any(|Each| Each.contains("link definition")),
		"{:?}",
		Evaluation.Errors
	);

	TestSupport::Scratch::Clean::Fn(&Directory);
}

#[test]
fn MissingStoreIsALoudFailureNotAnEmptyMatrix() {
	let Directory = TempDirectory("no-store");

	let Path = Directory.join("Matrix.md");

	std::fs::write(&Path, Structural_Fixture()).expect("write fixture");

	let Evaluation = Evaluate_At(&Directory, &Path);

	assert!(
		Evaluation
			.Errors
			.iter()
			.any(|Each| Each.contains("Target/Knowledge.redb is absent")),
		"{:?}",
		Evaluation.Errors
	);

	assert!(Evaluation.Drifts.is_empty());

	TestSupport::Scratch::Clean::Fn(&Directory);
}

#[test]
fn RendererAlignsTableColumns() {
	let Lines = Render(
		&[String::from("A"), String::from("Long")],

		&[vec![String::from("one"), String::from("two")]],
	);

	assert_eq!(Lines.len(), 3);

	assert!(Lines[0].starts_with("| A "));

	assert!(Lines[1].contains("| --- |"));

	assert!(Lines[2].contains("| one |"));
}

#[test]
fn GeneratorIdentityIsVersioned() {
	assert!(Generator.starts_with("Maintain.Tools.CoverageMatrix@"));
}