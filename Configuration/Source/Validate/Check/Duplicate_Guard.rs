//! # Validate::Check::Duplicate_Guard: fail when a test target redefines a shared TestSupport guard or fixture helper
//!
//! ## Contract
//!
//! - Scans every `Element/<Name>/Test` and `Substrate/<Name>/Test` tree and
//!   reports an `Error` for every local redefinition that a shared TestSupport
//!   owner already provides: `Environment_Guard`/`Root_Environment_Guard`,
//!   `Capture_Guard`/`Stage_Capture_Guard`, `static SERIAL`/`fn Serial(`/
//!   `fn Serial_Guard(`, `static CAPTURED`, `fn Last_Stage(`/
//!   `fn Clear_Captured(`, single-field `struct Temp`/`struct Scratch` RAII
//!   wrappers with `impl Drop`, and local `Write`/`Write_File`/`Write_Fixture`
//!   helpers whose body calls `fs::write` instead of
//!   `TestSupport::Scratch::Write::Fn`.
//! - Reports `no-duplicate-test-guards` for those redefinitions and
//!   `no-ad-hoc-test-scratch-roots` for `std::env::temp_dir` use in the governed
//!   shared-fixture Test trees: `Element/Maintain/Test`, `Element/Rest/Test`,
//!   `Element/Common/Test`, `Element/Exchange/Test`, `Element/Vine/Test`,
//!   `Element/Water/Test`, `Element/Cache/Test`, `Element/Mountain/Test`,
//!   `Substrate/Hosted/Test`, `Substrate/Store/Test`,
//!   `Substrate/Eliminate/Test`, `Substrate/Constructive/Test`,
//!   `Substrate/Connective/Test`, `Substrate/TestSupport/Test`.
//! - Shared TestSupport owners are the fix: `TestSupport::{Environment, Serial}`,
//!   `TestSupport::Scratch::{Dir, File, Clean, Temp, Write}` and (with the
//!   optional Hosted feature) `TestSupport::Stage::Capture`.
//!
//! ## Limits
//!
//! - Heuristic line scan of Test trees only; inline unit tests under
//!   `Configuration/Source/**/Test` are out of scope, and a differently named
//!   local helper is not reported.

/// Report local redefinitions of shared TestSupport guards and fixture helpers.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("duplicate-guard");

	let mut Guards:Vec<String> = Vec::new();

	let mut Scratch_Roots:Vec<String> = Vec::new();

	for Tree in Test_Trees(&Root) {
		for File in Walk(
			&Tree,
			&Walk_Options {
				Extensions:Some(&[".rs"]),

				Ignore_Directories,

				Ignore_File:None,

				Max_Bytes:None,
			},
		) {
			let Relative = Relative_To(&Root, &File);

			let Text = match Read_Text(&File) {
				Ok(Text) => Text,

				Err(Why) => {
					Out.Check("readable", false, &Why);

					continue;
				},
			};

			let Lines:Vec<&str> = Text.lines().collect();

			for (Index, Line) in Lines.iter().enumerate() {
				let Trimmed = Line.trim();

				if Trimmed.is_empty()
					|| Trimmed.starts_with("//")
					|| Trimmed.starts_with('"')
					|| Trimmed.contains(".contains(\"")
				{
					continue;
				}

				if Is_Duplicate_Guard(Trimmed) {
					Guards.push(format!(
						"{Relative}:{}: `{Trimmed}`",

						Index + 1
					));
				} else if Is_Write_Helper(Trimmed, &Lines, Index) {
					Guards.push(format!(
						"{Relative}:{}: `{Trimmed}`",

						Index + 1
					));
				}

				if Governed_Tree(&Relative) && Trimmed.contains("std::env::temp_dir") {
					Scratch_Roots.push(format!("{Relative}:{}: `{Trimmed}`", Index + 1));
				}
			}
		}
	}

	Guards.sort();

	Scratch_Roots.sort();

	if Guards.is_empty() {
		Out.Check(
			"no-duplicate-test-guards",

			true,

			"no local environment/serial/capture/temp/write guard redefinitions in Test trees",
		);
	} else {
		for Each in &Guards {
			Out.Check(
				"no-duplicate-test-guards",

				false,

				&format!(
					"{Each}: use TestSupport owners (Environment/Serial/Stage::Capture/Scratch::Temp/Scratch::Write)"
				),
			);
		}
	}

	if Scratch_Roots.is_empty() {
		Out.Check(
			"no-ad-hoc-test-scratch-roots",

			true,

			"no ad-hoc std::env::temp_dir scratch roots in shared-fixture Test trees",
		);
	} else {
		for Each in &Scratch_Roots {
			Out.Check(
				"no-ad-hoc-test-scratch-roots",

				false,

				&format!(
					"{Each}: use TestSupport::Scratch::Dir/File/Temp"
				),
			);
		}
	}

	Out
}

/// The `Element/<Name>/Test` and `Substrate/<Name>/Test` trees under `Root`.
fn Test_Trees(Root:&Path) -> Vec<PathBuf> {
	let mut Out = Vec::new();

	for Parent in ["Element", "Substrate"] {
		let Ok(Entries) = std::fs::read_dir(Root.join(Parent)) else {
			continue;
		};

		for Each in Entries.flatten() {
			let Candidate = Each.path().join("Test");

			if Candidate.is_dir() {
				Out.push(Candidate);
			}
		}
	}

	Out.sort();

	Out
}

/// Whether one trimmed line declares a guard or RAII wrapper that a shared
/// TestSupport owner replaces.
fn Is_Duplicate_Guard(Line:&str) -> bool {
	Line.starts_with("struct Environment_Guard {")
		|| Line.starts_with("struct Root_Environment_Guard {")
		|| Line.starts_with("struct Capture_Guard {")
		|| Line.starts_with("struct Stage_Capture_Guard {")
		|| Line.starts_with("static CAPTURED:")
		|| Line.starts_with("static SERIAL:")
		|| Line.starts_with("fn Serial(")
		|| Line.starts_with("fn Serial_Guard(")
		|| Line.starts_with("fn Last_Stage(")
		|| Line.starts_with("fn Clear_Captured(")
		|| Line == "struct Temp {"
		|| Line == "struct Scratch {"
		|| Line.starts_with("impl Drop for Temp {")
		|| Line.starts_with("impl Drop for Scratch {")
}

/// Whether one trimmed line declares a local write helper that duplicates
/// `TestSupport::Scratch::Write::Fn` instead of delegating to it.
fn Is_Write_Helper(Line:&str, Lines:&[&str], Index:usize) -> bool {
	let Signature = [
		"fn Write(",
		"pub fn Write(",
		"fn Write_File(",
		"pub fn Write_File(",
		"fn Write_Fixture(",
		"pub fn Write_Fixture(",
	]
	.iter()
	.any(|Prefix| Line.starts_with(Prefix));

	if !Signature {
		return false;
	}

	let End = (Index + 12).min(Lines.len());

	let Body = Lines[Index..End].join("\n");

	Body.contains("fs::write(") && !Body.contains("TestSupport::Scratch::Write::Fn")
}

/// Whether `Relative` belongs to one of the governed shared-fixture Test trees.
fn Governed_Tree(Relative:&str) -> bool {
	[
		"Element/Maintain/Test/",
		"Element/Rest/Test/",
		"Element/Common/Test/",
		"Element/Exchange/Test/",
		"Element/Vine/Test/",
		"Element/Water/Test/",
		"Element/Cache/Test/",
		"Element/Mountain/Test/",
		"Substrate/Hosted/Test/",
		"Substrate/Store/Test/",
		"Substrate/Eliminate/Test/",
		"Substrate/Constructive/Test/",
		"Substrate/Connective/Test/",
		"Substrate/TestSupport/Test/",
	]
	.iter()
	.any(|Prefix| Relative.starts_with(Prefix))
}

/// Directory names never scanned inside Test trees.
const Ignore_Directories:&[&str] = &[
	"node_modules",
	"Target",
	"target",
	"dist",
	"vendor",
	"Vendor",
	".git",
	"coverage",
];

use std::path::{Path, PathBuf};

use crate::Validate::{
	Options,
	Report,
	Repository::{Read_Text, Relative_To, Walk, Walk_Options},
};