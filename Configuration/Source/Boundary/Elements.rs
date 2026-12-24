//! # Boundary::Elements: audit every Element for boundary artifacts
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Result<Vec<ElementSummary::Struct>, String>`: audits every
//!   Element for its README plane/owner declaration, forbidden references,
//!   files, `Cargo.toml` dependencies, `package.json` dependencies, `pub use`
//!   facades and `.Water_Emit.json` generated manifests; Mountain's Water tree
//!   is audited at `Configuration/Generated/Water`, while Vine and Cocoon keep
//!   their own `Configuration/Generated`.
//! - `ElementSummary::Struct`: `Passed` is true when the Element declares its
//!   plane and carries no forbidden artifacts.
//! - `Check_Manifest::Fn(Generated, Out)`: audits one Element's generated tree
//!   against its `.Water_Emit.json`.
//! - `Generated_Root::Fn(Entry, Name)`: the generated tree audited for one
//!   Element.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - Water/Route is the owner of the Water ledgers and Research/Keys crate, so
//!   its own ledger references are not treated as violations.
//!
//! Schema index: this file declares its children and owns `Fn`.

pub mod Check_Manifest;

pub mod ElementSummary;

pub mod Generated_Root;

use std::path::Path;

use super::Contract::{ElementForbiddenFiles, ElementForbiddenTokens};
use super::Manifest::{Deps_Of, Package_Deps_Of};
use super::Report::{Allowed_File, Relative_Text};
use super::Scan::Scan_Tokens;

/// Audit every Element for its plane/owner declaration and forbidden artifacts.
///
/// # Errors
///
/// Returns an error when an Element README or Cargo manifest cannot be read or
/// parsed.
pub fn Fn(LandRoot:&Path) -> Result<Vec<ElementSummary::Struct>, String> {
	let mut Out = Vec::new();

	for Entry in Hosted::Walk::Entries::Fn(&LandRoot.join("Element")) {
		let Some(Name) = Entry.file_name().and_then(|Each| Each.to_str())
		else {
			continue;
		};

		if !Entry.is_dir() || Name.starts_with('.') {
			continue;
		}

		let ReadmePath = Entry.join("README.md");

		let Readme = std::fs::read_to_string(&ReadmePath)
			.map_err(|Cause| format!("{}: {Cause}", ReadmePath.display()))?;

		let Declared = Readme.contains("Plane")
			&& (Readme.contains("Owner") || Readme.contains("Plane:"));

		let ManifestPath = Entry.join("Cargo.toml");

		let Forbidden_Deps = match ManifestPath.is_file() {
			true => {
				let Manifest = std::fs::read_to_string(&ManifestPath).map_err(
					|Cause| format!("{}: {Cause}", ManifestPath.display()),
				)?;

				match Name == "Water" {
					true => Vec::new(),

					false => Deps_Of::Fn(&Manifest),
				}
			},

			false => Vec::new(),
		};

		let PackagePath = Entry.join("package.json");

		let mut Forbidden_Packages = match PackagePath.is_file() {
			true => {
				let Package =
					std::fs::read_to_string(&PackagePath).map_err(|Cause| {
						format!("{}: {Cause}", PackagePath.display())
					})?;

				match Name == "Water" {
					true => Vec::new(),

					false => Package_Deps_Of::Fn(&Package),
				}
			},

			false => Vec::new(),
		};

		let mut Forbidden_Refs = Vec::new();

		let mut Forbidden_Files = Vec::new();

		let mut Facades = Vec::new();

		if Name != "Water" {
			for File in Hosted::Walk::FilesAnySkipping::Fn(
				&Entry,
				&[],
				&[
					"Target",
					"node_modules",
					".git",
					"Documentation",
					"Research",
					"Test",
				],
			) {
				let Some(FileName) =
					File.file_name().and_then(|Each| Each.to_str())
				else {
					continue;
				};

				if ElementForbiddenFiles::Const.contains(&FileName) {
					if !Allowed_File::Fn(Name, &Relative_Text::Fn(&Entry, &File))
					{
						Forbidden_Files.push(File.display().to_string());
					}
				}
			}
		}

		for File in Hosted::Walk::FilesAnySkipping::Fn(
			&Entry,
			&["rs", "ts"],
			&[
				"Target",
				"node_modules",
				".git",
				"Documentation",
				"Research",
				"Test",
			],
		) {
			if File.file_name().and_then(|Each| Each.to_str())
				== Some("Boundary.rs")
			{
				continue;
			}

			let Text = std::fs::read_to_string(&File)
				.map_err(|Cause| format!("{}: {Cause}", File.display()))?;

			if Name != "Water" {
				for (Line, Token) in Scan_Tokens::Fn(
					&Text,
					&ElementForbiddenTokens::Const,
				) {
					Forbidden_Refs
						.push(format!("{}:{Line}: {Token}", File.display()));
				}
			}

			for (Index, Line) in Text.lines().enumerate() {
				if Line.trim_start().starts_with("pub use ") {
					Facades.push(format!(
						"{}:{}: {}",
						File.display(),
						Index + 1,
						Line.trim()
					));
				}
			}
		}

		let mut Manifests = Vec::new();

		Check_Manifest::Fn(
			&Generated_Root::Fn(&Entry, Name),
			&mut Manifests,
		);

		Forbidden_Refs.sort();

		Forbidden_Files.sort();

		Forbidden_Packages.sort();

		Facades.sort();

		Manifests.sort();

		Out.push(ElementSummary::Struct {
			Declared,
			Facades,
			Forbidden_Deps,
			Forbidden_Files,
			Forbidden_Packages,
			Forbidden_Refs,
			Manifests,
			Name:Name.to_string(),
		});
	}

	Ok(Out)
}
