//! # Derivation::CargoTable::Table: typed Cargo crate, feature and target rows

/// One declared Cargo feature row.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Feature {
	/// Feature name as declared in `[features]`.
	pub Name: String,

	/// Whether cargo enables the feature by default (`default` or in `default`'s
	/// value).
	pub Default: bool,

	/// Quoted string items of the feature value in declaration order (`default`
	/// members, umbrella members, enabled features or dependency tokens).
	pub Enables: Vec<String>,
}

/// One declared Cargo target row.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Target {
	/// Target name (explicit `name`, the package name for a conventional bin, or
	/// the file stem).
	pub Name: String,

	/// Closed target kind spelling: `Lib`, `Bin`, `Test`, `Bench` or `Example`.
	pub Kind: String,

	/// Crate-relative forward-slash target path.
	pub Path: String,
}

/// One first-party Cargo crate row.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Crate {
	/// Package name.
	pub Name: String,

	/// Land-root-relative crate directory (`Element/Maintain`).
	pub Relative_Dir: String,

	/// Declared features in manifest declaration order.
	pub Features: Vec<Feature>,

	/// Declared targets sorted by kind, name and path.
	pub Targets: Vec<Target>,
}

/// The typed Cargo/feature/test-target table for one Land root.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Table {
	/// Every first-party crate row in canonical order.
	pub Crates: Vec<Crate>,
}

/// Derive the typed Cargo table for `Root` from workspace Cargo metadata and
/// `SourceInventory::Crates` facts.
///
/// # Errors
///
/// Returns a named message when an owning manifest cannot be read or parsed.
pub fn Fn(Root: &Path) -> Result<Table, String> {
	let Infos = Crates::Collect(Root)?;

	let mut Out: Vec<Crate> = Vec::with_capacity(Infos.len());

	for Info in &Infos {
		let Manifest = Info.Dir.join("Cargo.toml");

		let Shown = Manifest
			.strip_prefix(Root)
			.map(|Each| Each.to_string_lossy().replace('\\', "/"))
			.unwrap_or_else(|_| Manifest.to_string_lossy().into_owned());

		let Text = Hosted::Scan::File::Text(&Manifest)
			.map_err(|Why| format!("cargo-table: read {Shown}: {Why}"))?;

		let Value: toml::Value = toml::from_str::<toml::Value>(Text.as_ref())
			.map_err(|Why| format!("cargo-table: parse {Shown}: {Why}"))?;

		let Table_Value = Value.get("features").and_then(toml::Value::as_table);

		let Order = Feature_Order(Text.as_ref());

		let mut Features: Vec<(usize, Feature)> = Info
			.Features
			.iter()
			.map(|Each| {
				let Enables: Vec<String> = Table_Value
					.and_then(|Table| Table.get(&Each.Name))
					.and_then(toml::Value::as_array)
					.map(|Each| {
						Each.iter()
							.filter_map(toml::Value::as_str)
							.map(str::to_string)
							.collect()
					})
					.unwrap_or_default();

				let Position = Order
					.iter()
					.position(|Name| Name == &Each.Name)
					.unwrap_or(usize::MAX);

				(
					Position,
					Feature {
						Name: Each.Name.clone(),

						Default: Each.Default,

						Enables,
					},
				)
			})
			.collect();

		Features.sort_by(|Left, Right| {
			Left
				.0
				.cmp(&Right.0)
				.then_with(|| Left.1.Name.cmp(&Right.1.Name))
		});

		Out.push(Crate {
			Name: Info.Name.clone(),

			Relative_Dir: Info.Relative_Dir.clone(),

			Features: Features.into_iter().map(|(_, Each)| Each).collect(),

			Targets: Info
				.Targets
				.iter()
				.map(|Each| Target {
					Name: Each.Name.clone(),

					Kind: Each.Kind.As_Str().to_string(),

					Path: Each.Path.clone(),
				})
				.collect(),
		});
	}

	Ok(Table { Crates: Out })
}

impl Table {
	/// The crate row named `Name`, when derived.
	pub fn Crate(&self, Name: &str) -> Option<&Crate> {
		self.Crates.iter().find(|Each| Each.Name == Name)
	}

	/// Every feature row of `Name` in declaration order.
	pub fn Features_Of(&self, Name: &str) -> Vec<&Feature> {
		self.Crate(Name)
			.map(|Each| Each.Features.iter().collect())
			.unwrap_or_default()
	}

	/// One feature row of `Name`, when declared.
	pub fn Feature(&self, Name: &str, Feature_Name: &str) -> Option<&Feature> {
		self.Crate(Name)
			.and_then(|Each| Each.Features.iter().find(|Row| Row.Name == Feature_Name))
	}

	/// Features cargo enables by default for `Name`.
	pub fn Default_Features(&self, Name: &str) -> Vec<&str> {
		self.Features_Of(Name)
			.into_iter()
			.filter(|Each| Each.Default)
			.map(|Each| Each.Name.as_str())
			.collect()
	}

	/// The string items of `Name`'s `default` feature value in declaration order.
	pub fn Default_Enables(&self, Name: &str) -> Vec<&str> {
		self.Feature(Name, "default")
			.map(|Each| Each.Enables.iter().map(String::as_str).collect())
			.unwrap_or_default()
	}

	/// Every target row of `Name`.
	pub fn Targets_Of(&self, Name: &str) -> Vec<&Target> {
		self.Crate(Name)
			.map(|Each| Each.Targets.iter().collect())
			.unwrap_or_default()
	}

	/// The `[[test]]` target rows of `Name`.
	pub fn Test_Targets_Of(&self, Name: &str) -> Vec<&Target> {
		self.Targets_Of(Name)
			.into_iter()
			.filter(|Each| Each.Kind == "Test")
			.collect()
	}

	/// Every `[[test]]` target row across the workspace as `(crate, target)`.
	pub fn Test_Targets(&self) -> Vec<(&str, &Target)> {
		self.Crates
			.iter()
			.flat_map(|Each| {
				Each.Targets
					.iter()
					.filter(|Row| Row.Kind == "Test")
					.map(move |Row| (Each.Name.as_str(), Row))
			})
			.collect()
	}

	/// Canonical SHA-256 over the table rows through `Hosted::Digest::Parts`.
	pub fn Digest(&self) -> String {
		let mut Parts: Vec<String> = vec![String::from("land.cargo-table/1")];

		for Each in &self.Crates {
			Parts.push(format!("crate\t{}\t{}", Each.Relative_Dir, Each.Name));

			for Row in &Each.Features {
				Parts.push(format!(
					"feature\t{}\t{}\t{}\t{}",
					Each.Name,
					Row.Name,
					Row.Default,
					Row.Enables.join(",")
				));
			}

			for Row in &Each.Targets {
				Parts.push(format!(
					"target\t{}\t{}\t{}\t{}",
					Each.Name, Row.Kind, Row.Name, Row.Path
				));
			}
		}

		let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

		Hosted::Digest::Parts::Fn(&Refs)
	}

	/// Deterministic pretty JSON of the table.
	///
	/// # Errors
	///
	/// Returns a serialization message when the table cannot be encoded.
	pub fn JSON(&self) -> Result<String, String> {
		serde_json::to_string_pretty(self)
			.map_err(|Why| format!("cargo-table: {Why}"))
	}
}

/// Feature keys of one manifest `[features]` section in declaration order.
fn Feature_Order(Text: &str) -> Vec<String> {
	let mut Order: Vec<String> = Vec::new();

	let mut In_Features = false;

	let mut Statement = String::new();

	for Raw in Text.lines() {
		let Line = Strip_Comment(Raw);

		let Trimmed = Line.trim();

		if Trimmed.is_empty() {
			continue;
		}

		if Statement.is_empty() {
			if Trimmed.starts_with('[') && Trimmed.ends_with(']') {
				In_Features = Trimmed == "[features]";

				continue;
			}

			if !In_Features {
				continue;
			}
		}

		if !Statement.is_empty() {
			Statement.push(' ');
		}

		Statement.push_str(Trimmed);

		if Bracket_Depth(&Statement) > 0 {
			continue;
		}

		let Finished = std::mem::take(&mut Statement);

		let Some((Name, _)) = Finished.split_once('=') else {
			continue;
		};

		let Key = Name.trim().trim_matches('"').to_string();

		if !Key.is_empty() {
			Order.push(Key);
		}
	}

	Order
}

fn Strip_Comment(Line: &str) -> String {
	let mut Out = String::new();

	let mut In_String = false;

	for Character in Line.chars() {
		match Character {
			'"' => {
				In_String = !In_String;

				Out.push(Character);
			}

			'#' if !In_String => break,

			_ => Out.push(Character),
		}
	}

	Out
}

fn Bracket_Depth(Text: &str) -> i32 {
	let mut Depth = 0;

	let mut In_String = false;

	for Character in Text.chars() {
		match Character {
			'"' => In_String = !In_String,

			'[' if !In_String => Depth += 1,

			']' if !In_String => Depth -= 1,

			_ => {},
		}
	}

	Depth
}

use std::path::Path;

use crate::Derivation::SourceInventory::Crates;
