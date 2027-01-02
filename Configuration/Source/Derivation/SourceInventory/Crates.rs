//! # Derivation::SourceInventory::Crates: owning crate discovery for the first-party source inventory
//!
//! ## Contract
//!
//! - `Collect(Root)` finds every `Cargo.toml` under `Element`, `Substrate` and
//!   `TelemetryStack`, parses its `[package] name` and `[lib] path` through
//!   `toml::Value`, and records the crate directory, source root, lib file and
//!   the `Cargo::Features`/`Cargo::Targets` facts of the manifest.
//! - `Find(Crates, Relative)` returns the deepest crate directory owning one
//!   land-root-relative path; a file without an owning crate is refused by the
//!   walker.
//!
//! ## Limits
//!
//! - Manifest facts only; source walking and parsing live in `Scan`/`Rust`/
//!   `TypeScript`.

/// One first-party crate root.
#[derive(Debug, Clone)]
pub struct Info {
	/// Absolute crate directory.
	pub Dir: PathBuf,

	/// Land-root-relative crate directory (`Element/Maintain`).
	pub Relative_Dir: String,

	/// Cargo package name (`Maintain`).
	pub Name: String,

	/// Crate-relative `[lib] path`, when the manifest declares one.
	pub Lib_Relative: Option<String>,

	/// Crate-relative source root directory (`Configuration/Source` or `Source`).
	pub Source_Root_Relative: String,

	/// Lib root file relative to the source root (`Library.rs`).
	pub Lib_Rel_Source: String,

	/// Declared Cargo feature facts.
	pub Features: Vec<Cargo::Feature>,

	/// Declared Cargo target facts (lib/bin/test/bench/example).
	pub Targets: Vec<Cargo::Target>,
}

/// Discover every first-party crate rooted under `Element`, `Substrate` and
/// `TelemetryStack`.
pub fn Collect(Root: &Path) -> Result<Vec<Info>, String> {
	let Mut_Crates: Vec<Info> = Vec::new();

	for Area in ["Element", "Substrate", "TelemetryStack"] {
		let Area_Dir = Root.join(Area);

		if !Area_Dir.is_dir() {
			continue;
		}

		let Options = Hosted::Scan::Options::ScanOptionsRow {
			Extensions: &["toml"],

			Skip_Directories: &[
				"Target",
				"target",
				"node_modules",
				".git",
				"Documentation",
				"dist",
				"build",
			],

			Refuse_Errors: true,

			..Hosted::Scan::Options::ScanOptionsRow::Empty()
		};

		let Manifests = Hosted::Scan::Files::Try(&Area_Dir, &Options)?;

		for Manifest_Path in Manifests {
			if Manifest_Path.file_name().and_then(|Each| Each.to_str()) != Some("Cargo.toml") {
				continue;
			}

			let Text = Hosted::Scan::File::Text(&Manifest_Path).map_err(|Why| {
				format!(
					"source-inventory: read {}: {Why}",
					Paths::Relative(Root, &Manifest_Path)
				)
			})?;

			let Value: toml::Value = toml::from_str::<toml::Value>(Text.as_ref()).map_err(|Why| {
				format!(
					"source-inventory: parse {}: {Why}",
					Paths::Relative(Root, &Manifest_Path)
				)
			})?;

			let Some(Package) = Value.get("package") else {
				continue;
			};

			let Some(Name) = Package.get("name").and_then(|Each| Each.as_str()) else {
				continue;
			};

			let Dir = Manifest_Path
				.parent()
				.map(Path::to_path_buf)
				.unwrap_or_else(|| Area_Dir.clone());

			let Relative_Dir = Paths::Relative(Root, &Dir);

			let Lib_Relative = Value
				.get("lib")
				.and_then(|Each| Each.get("path"))
				.and_then(|Each| Each.as_str())
				.map(str::to_string);

			let (Source_Root_Relative, Lib_Rel_Source) = match &Lib_Relative {
				Some(Lib) => {
					let (Parent, File) = match Lib.rsplit_once('/') {
						Some((Head, Name)) => (Head.to_string(), Name.to_string()),

						None => (String::new(), Lib.clone()),
					};

					(Parent, File)
				},

				None => (String::from("Source"), String::from("Library.rs")),
			};

			let Features = Cargo::Features(&Value);

			let Targets = Cargo::Targets(
				&Value,
				&Dir,
				Name,
				&Source_Root_Relative,
				&Lib_Rel_Source,
			);

			Mut_Crates.push(Info {
				Dir,
				Relative_Dir,
				Name: Name.to_string(),
				Lib_Relative,
				Source_Root_Relative,
				Lib_Rel_Source,
				Features,
				Targets,
			});
		}
	}

	Mut_Crates.sort_by(|Left, Right| {
		Left
			.Relative_Dir
			.cmp(&Right.Relative_Dir)
			.then_with(|| Left.Name.cmp(&Right.Name))
	});

	Ok(Mut_Crates)
}

/// The deepest crate owning one land-root-relative path.
pub fn Find<'a>(Crates: &'a [Info], Relative: &str) -> Option<&'a Info> {
	Crates
		.iter()
		.filter(|Each| {
			!Each.Relative_Dir.is_empty()
				&& (Relative == Each.Relative_Dir
					|| Relative.starts_with(&format!("{}/", Each.Relative_Dir)))
		})
		.max_by_key(|Each| Each.Relative_Dir.len())
}

use std::path::{Path, PathBuf};

use super::{Cargo, Paths};
