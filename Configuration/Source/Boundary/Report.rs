//! # Boundary::Report: scan Maintain and return its boundary summary
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Result<Summary::Struct, String>`: scans Maintain's
//!   `Configuration/Source`, the `Derive`, `Generator` and `Runtime` leaf
//!   crates' `Source` (and `Override`/`Generated` when present) and
//!   `Cargo.toml`, checks forbidden references, files, dependencies and
//!   cross-plane `pub use` facades through the shared
//!   `Common::Boundary::Rule::{FacadeRoot, FacadeAllowed}` rule and exception
//!   owner; local barrel re-exports are allowed.
//! - `Summary::Struct`: `Passed` is true when no forbidden references, files,
//!   dependencies or cross-plane facades.
//! - `Crate_Root::Fn(LandRoot)`: resolves the Maintain crate root from either
//!   LandRoot or MaintainRoot.
//! - `Relative_Text::Fn(Root, Path)`: relative path with forward slashes.
//! - `Allowed_File::Fn(Element, Relative)`: whether `Relative` is Maintain's
//!   key-sorting formatter, not research keys.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - Skips `Target`, `node_modules` and `.git` while walking.
//!
//! Schema index: this file declares its children and owns `Fn`.

pub mod Allowed_File;

pub mod Crate_Root;

pub mod Relative_Text;

pub mod Summary;

/// Scan Maintain and return its boundary summary.
///
/// # Errors
///
/// Returns an error when `Cargo.toml` cannot be read or parsed.
pub fn Fn(LandRoot:&Path) -> Result<Summary::Struct, String> {
	let Root = Crate_Root::Fn(LandRoot);

	let ManifestPath = Root.join("Cargo.toml");

	let Manifest = M!((std::fs::read_to_string(&ManifestPath)) |> Context(ManifestPath.display()))?;

	let mut Summary = Summary::Struct {
		Forbidden_Deps:Deps_Of::Fn(&Manifest),
		..Summary::Struct::default()
	};

	Named_Files::Fn(
		&Root.join("Configuration"),
		&[
			"Keys.json",
			"Classification.json",
			"RouteState.json",
			"Coverage.json",
			"Parity.json",
			"Replay.json",
			"Unobservable.json",
		],
		&mut Summary.Research_Files,
	);

	let Sources = [
		Root.join("Configuration/Source"),
		Root.join("Derive/Source"),
		Root.join("Implementation/Source"),
		Root.join("Generator/Source"),
		Root.join("Runtime/Source"),
		Root.join("Codegen/Source"),
		Root.join("FeatureCore/Source"),
		Root.join("Knowledge/Source"),
		Root.join("Configuration/Override"),
		Root.join("Configuration/Generated"),
	];

	for Source in Sources {
		if !Source.is_dir() {
			continue;
		}

		for File in Hosted::Walk::FilesAnySkipping::Fn(
			&Source,
			&["rs"],
			&["Target", "node_modules", ".git"],
		) {
			if File == Root.join("Configuration/Source/Boundary.rs") {
				continue;
			}

			let Text = M!((std::fs::read_to_string(&File)) |> Context(File.display()))?;

			Summary.Files_Scanned += 1;

			for (Line, Token) in Scan_Text::Fn(&Text) {
				Summary
					.Forbidden_Refs
					.push(format!("{}:{Line}: {Token}", File.display()));
			}

			let Relative = Relative_Text::Fn(&Root, &File);

			for (Line, Facade) in Facades_Of::Fn(&Text) {
				let Allowed =
					FacadeRoot::Fn(&Facade).is_some_and(|Facade_Root| {
						FacadeAllowed::Fn(&Relative, &Facade_Root)
					});

				if Allowed {
					continue;
				}

				Summary
					.Facades
					.push(format!("{}:{Line}: {Facade}", File.display()));
			}
		}
	}

	Summary.Forbidden_Refs.sort();

	Summary.Research_Files.sort();

	Summary.Forbidden_Deps.sort();

	Summary.Facades.sort();

	Ok(Summary)
}

use std::path::Path;

use Common::Boundary::Rule::{FacadeAllowed, FacadeRoot};

use super::{
	Contract::ForbiddenDeps,
	Manifest::Deps_Of,
	Scan::{Facades_Of, Named_Files, Scan_Text},
};
