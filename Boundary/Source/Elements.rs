//! # Boundary::Elements: audit every Element for boundary artifacts
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Result<Vec<ElementSummary::ElementsElementSummary>,
//!   String>`: audits every workspace Element for its README plane/owner
//!   declaration, forbidden references, files, `Cargo.toml` dependencies,
//!   `package.json` dependencies and cross-plane `pub use` facades through the
//!   shared `Common::Boundary::Rule::{FacadeRoot, FacadeAllowed}` rule and
//!   exception owner; local barrel re-exports are allowed. Forbidden token hits
//!   honor the shared `Common::Boundary::Rule::TokenAllowed` exception owner,
//!   and each Element's own `Boundary` rule files are not scanned as product
//!   references. Element directories excluded by the root `Cargo.toml`
//!   `[workspace] exclude` list are skipped.
//! - `ElementSummary::ElementsElementSummary`: `Passed` is true when the
//!   Element declares its plane and carries no forbidden artifacts.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//!
//! Schema index: this file declares its children and owns `Fn`.

pub mod ElementSummary;

/// Audit every Element for its plane/owner declaration and forbidden artifacts.
/// Only cross-plane `pub use` facades are refused; local barrel re-exports are
/// allowed and allowlisted cross-crate re-exports are skipped.
///
/// # Errors
///
/// Returns an error when an Element README or Cargo manifest cannot be read or
/// parsed.
pub fn Fn(
	LandRoot: &Path,
) -> Result<Vec<ElementSummary::ElementsElementSummary>, String> {
	let mut Out = Vec::new();

	for Entry in Hosted::Workspace::Element_Directories(LandRoot) {
		let Some(Name) = Entry.file_name().and_then(|Each| Each.to_str())
		else {
			continue;
		};

		let ReadmePath = Entry.join("README.md");

		let Readme = M!((Hosted::Scan::File::Text(&ReadmePath)) |> Context(ReadmePath.display()))?;

		let Declared = Readme.contains("Plane")
			&& (Readme.contains("Owner") || Readme.contains("Plane:"));

		let ManifestPath = Entry.join("Cargo.toml");

		let Forbidden_Deps = match ManifestPath.is_file() {
			true => {
				let Manifest = M!((Hosted::Scan::File::Text(&ManifestPath)) |> Context(ManifestPath.display()))?;

				Deps_Of::Fn(&Manifest)
			},

			false => Vec::new(),
		};

		let PackagePath = Entry.join("package.json");

		let mut Forbidden_Packages = match PackagePath.is_file() {
			true => {
				let Package = Hosted::Scan::File::Text(&PackagePath).map_err(
					|Cause| format!("{}: {Cause}", PackagePath.display()),
				)?;

				Package_Deps_Of::Fn(&Package)
			},

			false => Vec::new(),
		};

		let mut Forbidden_Refs = Vec::new();

		let mut Forbidden_Files = Vec::new();

		let mut Facades = Vec::new();

		for File in Hosted::Walk::FilesAnySkipping::Fn(
			&Entry,
			&[],
			&[
				"Target",
				"node_modules",
				".git",
				"Documentation",
				"Research",
			],
		) {
			let Some(FileName) =
				File.file_name().and_then(|Each| Each.to_str())
			else {
				continue;
			};

			let Relative = Relative_Text::Fn(&Entry, &File);

			if Test_Path::Fn(&Relative) {
				continue;
			}

			if ElementForbiddenFiles::Const.contains(&FileName) {
				Forbidden_Files.push(File.display().to_string());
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
			],
		) {
			let Relative = Relative_Text::Fn(&Entry, &File);

			if Test_Path::Fn(&Relative) {
				continue;
			}

			if Boundary_Rule_File::Fn(&Relative) {
				continue;
			}

			let Text = M!((Hosted::Scan::File::Text(&File)) |> Context(File.display()))?;

			for (Line, Token) in
				Scan_Tokens::Fn(&Text, &ElementForbiddenTokens::Const)
			{
				if TokenAllowed::Fn(&Relative, Token) {
					continue;
				}

				Forbidden_Refs
					.push(format!("{}:{Line}: {Token}", File.display()));
			}

			for (Line, Facade) in Facades_Of::Fn(&Text) {
				let Allowed =
					FacadeRoot::Fn(&Facade).is_some_and(|Facade_Root| {
						FacadeAllowed::Fn(&Relative, &Facade_Root)
					});

				if Allowed {
					continue;
				}

				Facades.push(format!("{}:{Line}: {Facade}", File.display()));
			}
		}

		Forbidden_Refs.sort();

		Forbidden_Files.sort();

		Forbidden_Packages.sort();

		Facades.sort();

		Out.push(ElementSummary::ElementsElementSummary {
			Declared,
			Facades,
			Forbidden_Deps,
			Forbidden_Files,
			Forbidden_Packages,
			Forbidden_Refs,
			Name: Name.to_string(),
		});
	}

	Ok(Out)
}

use std::path::Path;

use Common::Boundary::Rule::{FacadeAllowed, FacadeRoot, TokenAllowed};

use super::{
	Contract::{ElementForbiddenFiles, ElementForbiddenTokens},
	Manifest::{Deps_Of, Package_Deps_Of},
	Report::Relative_Text,
	Scan::{Boundary_Rule_File, Facades_Of, Scan_Tokens},
	Test_Path,
};
