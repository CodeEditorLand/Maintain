//! # Validate::Check::Duplicate_Guard: fail when a test target redefines a shared TestSupport guard or fixture helper
//!
//! ## Contract
//!
//! - Scans every crate `Test` tree under `Element` and `Substrate` (a `Test`
//!   directory beside a crate root at any depth, including Water subcrates and
//!   leaf crates; `Source`/`Configuration` inline test directories are skipped)
//!   and reports an `Error` for every local redefinition that a shared
//!   TestSupport owner already provides: `Environment_Guard`/`Root_Environment_Guard`,
//!   `Capture_Guard`/`Stage_Capture_Guard`, `static SERIAL`/`fn Serial(`/
//!   `fn Serial_Guard(`, `static CAPTURED`, `fn Last_Stage(`/
//!   `fn Clear_Captured(`, single-field `struct Temp`/`struct Scratch` RAII
//!   wrappers with `impl Drop`, and local `Write`/`Write_File`/`Write_Fixture`
//!   helpers whose body calls `fs::write` instead of
//!   `TestSupport::Scratch::Write::Fn`.
//! - Reports `no-duplicate-test-guards` for those redefinitions and
//!   `no-ad-hoc-test-scratch-roots` for `std::env::temp_dir` use in every
//!   scanned crate Test tree (all 44 current Element/Substrate Test trees,
//!   including Water subcrates and leaf crates).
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
		let mut Files = Vec::new();

		Rust_Files(&Tree, &mut Files);

		Files.sort();

		for File in Files {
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

				if Trimmed.contains("std::env::temp_dir") {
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

			"no ad-hoc std::env::temp_dir scratch roots in crate Test trees",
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

/// Every crate `Test` tree under `Element` and `Substrate` at any crate depth.
fn Test_Trees(Root:&Path) -> Vec<PathBuf> {
	let mut Out = Vec::new();

	for Parent in ["Element", "Substrate"] {
		Collect_Test_Trees(&Root.join(Parent), &mut Out);
	}

	Out.sort();

	Out.dedup();

	Out
}

/// Collect crate-root `Test` directories below `Directory`, skipping inline
/// `Source`/`Configuration` unit-test trees and build/vendor directories.
fn Collect_Test_Trees(Directory:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		if !Path.is_dir() {
			continue;
		}

		let Name = Path.file_name().and_then(|Value| Value.to_str()).unwrap_or("");

		if Name == "Test" {
			Out.push(Path);

			continue;
		}

		if matches!(
			Name,
			"Source" | "Configuration" | "Dependency" | "Documentation" | "Generated"
				| "generated" | "Target" | "target" | "node_modules" | "dist" | "vendor"
				| "Vendor" | ".git" | "coverage" | ".turbo" | ".astro"
		) {
			continue;
		}

		Collect_Test_Trees(&Path, Out);
	}
}

/// Collect every `.rs` file below one crate `Test` tree without workspace
/// exclusions, so excluded crates (for example `Element/Water`) are still
/// audited.
fn Rust_Files(Directory:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		if Path.is_dir() {
			let Name = Path.file_name().and_then(|Value| Value.to_str()).unwrap_or("");

			if Ignore_Directories.contains(&Name) {
				continue;
			}

			Rust_Files(&Path, Out);
		} else if Path.extension().and_then(|Value| Value.to_str()) == Some("rs") {
			Out.push(Path);
		}
	}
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

use ::ValidateModel::{
	Options,
	Report,
	Repository::{Read_Text, Relative_To},
};