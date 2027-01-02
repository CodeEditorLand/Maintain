//! # Derivation::SourceInventory::Cargo: Cargo.toml feature and target facts
//!
//! ## Contract
//!
//! - `Features(Value)` reads the `[features]` table of one parsed Cargo.toml:
//!   every array-valued feature entry becomes one `Feature` with its `Name` and
//!   `Default` flag (named `default`, or listed in the `default` feature list),
//!   sorted by name; a manifest without `[features]` yields no rows.
//! - `Targets(Value, Dir, Package, Source_Root_Relative, Lib_Rel_Source)` reads
//!   the crate lib (explicit `[lib]` or the conventional lib file when it
//!   exists) and each declared `[[bin]]`, `[[test]]`, `[[bench]]` and
//!   `[[example]]` entry as one `Target` with `Name`, closed `Kind` and
//!   crate-relative forward-slash `Path`; entries whose path cannot be resolved
//!   are skipped, never invented.
//!
//! ## Limits
//!
//! - Manifest facts only; Cargo auto-discovery heuristics beyond the Land lib
//!   and bin conventions are not evaluated.

/// One declared Cargo feature fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Feature {
	/// Feature name.
	pub Name: String,

	/// Whether cargo enables the feature by default.
	pub Default: bool,
}

/// One declared Cargo target fact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
	/// Target name.
	pub Name: String,

	/// Closed target kind.
	pub Kind: CargoTargetKind::Enum,

	/// Crate-relative forward-slash target path.
	pub Path: String,
}

/// Discover the declared feature facts of one manifest value.
pub fn Features(Value: &toml::Value) -> Vec<Feature> {
	let Some(Table) = Value.get("features").and_then(|Each| Each.as_table()) else {
		return Vec::new();
	};

	let Default_List: Vec<String> = Table
		.get("default")
		.and_then(|Each| Each.as_array())
		.map(|Each| {
			Each.iter()
				.filter_map(|Item| Item.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default();

	let mut Out: Vec<Feature> = Vec::new();

	for (Name, Entry) in Table {
		if !Entry.is_array() {
			continue;
		}

		let Default = Name == "default"
			|| Default_List.iter().any(|Each| Each == Name);

		Out.push(Feature { Name: Name.clone(), Default });
	}

	Out.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

	Out
}

/// Discover the declared Cargo target facts of one manifest value.
pub fn Targets(
	Value: &toml::Value,

	Dir: &Path,

	Package: &str,

	Source_Root_Relative: &str,

	Lib_Rel_Source: &str,
) -> Vec<Target> {
	let mut Out: Vec<Target> = Vec::new();

	let Lib_Path = match Value
		.get("lib")
		.and_then(|Each| Each.get("path"))
		.and_then(|Each| Each.as_str())
	{
		Some(Lib) => Some(Normalize(Lib)),

		None => {
			let Conventional = match Source_Root_Relative.is_empty() {
				true => Lib_Rel_Source.to_string(),

				false => format!("{Source_Root_Relative}/{Lib_Rel_Source}"),
			};

			match Dir.join(Conventional.as_str()).is_file() {
				true => Some(Conventional),

				false => None,
			}
		},
	};

	if let Some(Lib) = Lib_Path {
		let Name = Value
			.get("lib")
			.and_then(|Each| Each.get("name"))
			.and_then(|Each| Each.as_str())
			.unwrap_or(Package)
			.to_string();

		Out.push(Target { Name, Kind: CargoTargetKind::Enum::Lib, Path: Lib });
	}

	for (Key, Kind) in [
		("bin", CargoTargetKind::Enum::Bin),
		("test", CargoTargetKind::Enum::Test),
		("bench", CargoTargetKind::Enum::Bench),
		("example", CargoTargetKind::Enum::Example),
	] {
		let Some(Entries) = Value.get(Key).and_then(|Each| Each.as_array()) else {
			continue;
		};

		for Entry in Entries {
			let Explicit_Path = Entry
				.get("path")
				.and_then(|Each| Each.as_str())
				.map(Normalize);

			let Explicit_Name = Entry
				.get("name")
				.and_then(|Each| Each.as_str())
				.map(str::to_string);

			let Path = match Explicit_Path {
				Some(Path) => Path,

				None => match Kind {
					CargoTargetKind::Enum::Bin => {
						let Conventional = match Source_Root_Relative.is_empty() {
							true => String::from("Main.rs"),

							false => format!("{Source_Root_Relative}/Main.rs"),
						};

						match Dir.join(Conventional.as_str()).is_file() {
							true => Conventional,

							false => continue,
						}
					},

					_ => continue,
				},
			};

			let Name = match Explicit_Name {
				Some(Name) => Name,

				None => match Kind {
					CargoTargetKind::Enum::Bin => Package.to_string(),

					_ => Path_Stem(&Path),
				},
			};

			Out.push(Target { Name, Kind, Path });
		}
	}

	Out.sort_by(|Left, Right| {
		Left
			.Kind
			.As_Str()
			.cmp(Right.Kind.As_Str())
			.then_with(|| Left.Name.cmp(&Right.Name))
			.then_with(|| Left.Path.cmp(&Right.Path))
	});

	Out
}

fn Normalize(Path: &str) -> String {
	super::Paths::Resolve_Relative("", Path)
}

fn Path_Stem(Path: &str) -> String {
	let Name = Path.rsplit('/').next().unwrap_or(Path);

	Name.rsplit_once('.')
		.map(|(Head, _)| Head.to_string())
		.unwrap_or_else(|| Name.to_string())
}

use std::path::Path;

use Common::Ontology::Migration::Inventory::CargoTargetKind;
