//! # WorkspaceTopology::Emit: project the topology onto typed artifacts and manifests
//!
//! ## Contract
//!
//! - `Projected_Texts(Root, Map)`: every owned file's expected text: the typed
//!   Rust and TypeScript projections, each `package.json` with only its owned
//!   `exports` and internal dependency entries spliced, each `tsconfig*.json`
//!   with only its owned `compilerOptions.paths` spliced, each vitest/Astro
//!   configuration with only its marked alias block spliced, and root
//!   `Cargo.toml` with only `[workspace] members` and internal
//!   `[workspace.dependencies]` entries updated through `toml_edit`. A manifest
//!   whose owned sections already match keeps its exact current text, so
//!   external dependency entries, key order and comments stay byte-identical.
//! - `Fn(Root)`: write every changed owned file, creating parent directories
//!   for the typed projections; return the changed paths.
//! - `Check(Root)`: report every owned file whose expected text differs from
//!   disk without writing.
//! - `Projection_Texts(Map)`: the two typed projections keyed by their
//!   Land-relative paths.
//!
//! ## Limits
//!
//! - Never writes `Target`. Refuses to insert a source-alias block into a
//!   configuration that lacks the marker lines; the markers are added once by
//!   hand when a configuration is enrolled in the topology.

/// Render the two typed projections keyed by their Land-relative paths.
pub fn Projection_Texts(
	Map:&super::Model::Map,
) -> Result<Vec<(&'static str, String)>, String> {

	Ok(vec![
		(super::Contract::Rust_Projection_Relative, super::Render::Rust(Map)?),

		(
			super::Contract::TypeScript_Projection_Relative,

			super::Render::TypeScript(Map)?,
		),
	])
}

/// Build every owned file's expected text.
pub fn Projected_Texts(
	Root:&Path,

	Map:&super::Model::Map,
) -> Result<Vec<(String, String)>, String> {

	let mut Texts:Vec<(String, String)> = Vec::new();

	for (Relative, Text) in Projection_Texts(Map)? {
		Texts.push((Relative.to_string(), Text));
	}

	for Package in &Map.Packages {
		let Text = Read(&Root.join(&Package.Manifest), &Package.Manifest)?;

		let Data:serde_json::Value = serde_json::from_str(&Text)
			.map_err(|Why| format!("parse {}: {Why}", Package.Manifest))?;

		let mut Next = Text.clone();

		let Rules = Map.Exports_Of(&Package.Key);

		if !Rules.is_empty() {
			let Expected = super::Render::Exports_Value(&Rules);

			if Data.get("exports") != Some(&Expected) {
				let Value_Text = super::Render::Exports_Text(&Rules, 1)?;

				Next = super::Splice::Replace_Member(
					&Next,

					&["exports"],

					&Value_Text,
				)?;
			}
		}

		for Edge in Map.Dependencies_Of(&Package.Key) {
			let Actual = Data
				.get(&Edge.Group)
				.and_then(|Each| Each.as_object())
				.and_then(|Each| Each.get(Edge.Name.as_str()))
				.and_then(|Each| Each.as_str());

			if Actual == Some(Edge.Specifier.as_str()) {
				continue;
			}

			let Value_Text = super::Render::JSON_Quote(&Edge.Specifier)?;

			if Actual.is_some() {
				Next = super::Splice::Replace_Member(
					&Next,

					&[Edge.Group.as_str(), Edge.Name.as_str()],

					&Value_Text,
				)?;
			} else {
				Next = super::Splice::Insert_Member(
					&Next,

					&[Edge.Group.as_str()],

					&Edge.Name,

					&Value_Text,

					2,
				)?;
			}
		}

		Texts.push((Package.Manifest.clone(), Next));
	}

	let mut Files:Vec<String> = Vec::new();

	for Row in &Map.Tsconfig_Paths {
		if !Files.iter().any(|Each| *Each == Row.File) {
			Files.push(Row.File.clone());
		}
	}

	for File in Files {
		let Text = Read(&Root.join(&File), &File)?;

		let Data:serde_json::Value = serde_json::from_str(&Text)
			.map_err(|Why| format!("parse {File}: {Why}"))?;

		let mut Pairs:Vec<(&str, &str)> = Vec::new();

		for Row in &Map.Tsconfig_Paths {
			if Row.File == File {
				Pairs.push((Row.Specifier.as_str(), Row.Target.as_str()));
			}
		}

		let Expected = super::Render::Paths_Value(&Pairs);

		let Actual =
			Data.get("compilerOptions").and_then(|Each| Each.get("paths"));

		if Actual == Some(&Expected) {
			Texts.push((File, Text));

			continue;
		}

		let Value_Text = super::Render::Paths_Text(&Pairs, 2)?;

		let Next = super::Splice::Replace_Member(
			&Text,

			&["compilerOptions", "paths"],

			&Value_Text,
		)?;

		Texts.push((File, Next));
	}

	let mut Block_Files:Vec<String> = Vec::new();

	for Row in &Map.Source_Aliases {
		if !Block_Files.iter().any(|Each| *Each == Row.File) {
			Block_Files.push(Row.File.clone());
		}
	}

	for File in Block_Files {
		let Text = Read(&Root.join(&File), &File)?;

		let mut Rows:Vec<&super::Model::Source_Alias> = Vec::new();

		for Row in &Map.Source_Aliases {
			if Row.File == File {
				Rows.push(Row);
			}
		}

		let Expected = super::Render::Alias_Block(&Rows)?;

		match super::Splice::Extract_Block(
			&Text,

			super::Contract::Alias_Begin,

			super::Contract::Alias_End,
		)? {
			Some(Actual) if Actual == Expected => {
				Texts.push((File, Text));
			},

			Some(_) => {
				let Next = super::Splice::Replace_Block(
					&Text,

					super::Contract::Alias_Begin,

					super::Contract::Alias_End,

					&Expected,
				)?
				.ok_or_else(|| {
					format!("{File}: source-alias markers disappeared")
				})?;

				Texts.push((File, Next));
			},

			None => {
				return Err(format!(
					"{File}: missing `{}` / `{}` marker lines around the \
					 generated alias block",
					super::Contract::Alias_Begin,

					super::Contract::Alias_End
				));
			},
		}
	}

	let Cargo_Path = Root.join(super::Contract::Cargo_Manifest_Relative);

	let Cargo_Text =
		Read(&Cargo_Path, super::Contract::Cargo_Manifest_Relative)?;

	let Cargo_Next = Cargo_Update(&Cargo_Text, Map)?;

	Texts.push((
		super::Contract::Cargo_Manifest_Relative.to_string(),

		Cargo_Next,
	));

	Ok(Texts)
}

/// Write every changed owned file; return the changed Land-relative paths.
pub fn Fn(Root:&Path) -> Result<Vec<String>, String> {

	let Map = super::Collect::Build(Root)?;

	let mut Changed:Vec<String> = Vec::new();

	for (Relative, Text) in Projected_Texts(Root, &Map)? {
		let At = Root.join(&Relative);

		if let Ok(Previous) = std::fs::read_to_string(&At) {
			if Previous == Text {
				continue;
			}
		}

		if let Some(Parent) = At.parent() {
			std::fs::create_dir_all(Parent).map_err(|Why| {
				format!(
					"create workspace topology projection directory {}: {Why}",

					Parent.display()
				)
			})?;
		}

		std::fs::write(&At, Text.as_bytes()).map_err(|Why| {
			format!("write workspace topology projection {Relative}: {Why}")
		})?;

		Changed.push(Relative);
	}

	Ok(Changed)
}

/// Report every owned file whose expected text differs from disk, without
/// writing.
pub fn Check(Root:&Path) -> Result<Vec<String>, String> {

	let Map = super::Collect::Build(Root)?;

	let mut Stale:Vec<String> = Vec::new();

	for (Relative, Text) in Projected_Texts(Root, &Map)? {
		let At = Root.join(&Relative);

		match std::fs::read_to_string(&At) {
			Ok(Previous) if Previous == Text => {},

			_ => Stale.push(Relative),
		}
	}

	Ok(Stale)
}

fn Read(At:&Path, Label:&str) -> Result<String, String> {

	std::fs::read_to_string(At).map_err(|Why| format!("read {Label}: {Why}"))
}

fn Cargo_Update(Text:&str, Map:&super::Model::Map) -> Result<String, String> {

	let Value:toml::Value = toml::from_str(Text)
		.map_err(|Why| format!("parse Cargo.toml: {Why}"))?;

	let Workspace = Value
		.as_table()
		.and_then(|Each| Each.get("workspace"))
		.and_then(|Each| Each.as_table())
		.ok_or_else(|| String::from("Cargo.toml has no [workspace] table"))?;

	let Actual_Members:Vec<String> = Workspace
		.get("members")
		.and_then(|Each| Each.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(String::from))
				.collect()
		})
		.unwrap_or_default();

	let Expected_Members:Vec<String> =
		Map.Crates.iter().map(|Each| Each.Directory.clone()).collect();

	let mut Actual_Internal:BTreeMap<String, (String, String)> =
		BTreeMap::new();

	if let Some(Dependencies) =
		Workspace.get("dependencies").and_then(|Each| Each.as_table())

	{
		for (Key, Dependency) in Dependencies {
			let Some(Table) = Dependency.as_table() else {
				continue;
			};

			let Some(Path) = Table.get("path").and_then(|Each| Each.as_str())

			else {
				continue;
			};

			if !super::Contract::Is_Internal_Crate_Path(Path) {
				continue;
			}

			let Package = Table
				.get("package")
				.and_then(|Each| Each.as_str())
				.unwrap_or(Key.as_str())
				.to_string();

			Actual_Internal.insert(Key.clone(), (Package, Path.to_string()));
		}
	}

	let mut Expected_Internal:BTreeMap<String, (String, String)> =
		BTreeMap::new();

	for Row in &Map.Workspace_Dependencies {
		Expected_Internal
			.insert(Row.Key.clone(), (Row.Package.clone(), Row.Path.clone()));
	}

	if Actual_Members == Expected_Members
		&& Actual_Internal == Expected_Internal
	{
		return Ok(Text.to_string());
	}

	let mut Document:toml_edit::DocumentMut = Text
		.parse()
		.map_err(|Why| format!("parse Cargo.toml for projection: {Why}"))?;

	{
		let Workspace = Document
			.as_table_mut()
			.get_mut("workspace")
			.and_then(|Each| Each.as_table_mut())
			.ok_or_else(|| {
				String::from("Cargo.toml has no [workspace] table")
			})?;

		let mut Members = toml_edit::Array::new();

		for Each in &Expected_Members {
			Members.push(Each.as_str());
		}

		Workspace.insert(
			"members",

			toml_edit::Item::Value(toml_edit::Value::Array(Members)),
		);

		let Dependencies = Workspace
			.get_mut("dependencies")
			.and_then(|Each| Each.as_table_mut())
			.ok_or_else(|| {
				String::from("Cargo.toml has no [workspace.dependencies] table")
			})?;

		let mut Remove:Vec<String> = Vec::new();

		for (Key, Item) in Dependencies.iter() {
			let Path = Item
				.as_value()
				.and_then(|Each| Each.as_inline_table())
				.and_then(|Each| Each.get("path"))
				.and_then(|Each| Each.as_str());

			if let Some(Path) = Path {
				if super::Contract::Is_Internal_Crate_Path(Path)

					&& !Expected_Internal.contains_key(Key)

				{
					Remove.push(Key.to_string());
				}
			}
		}

		for Key in Remove {
			Dependencies.remove(Key.as_str());
		}

		for (Key, (Package, Path)) in &Expected_Internal {
			let mut Entry = toml_edit::InlineTable::new();

			Entry.insert("package", toml_edit::Value::from(Package.as_str()));

			Entry.insert("path", toml_edit::Value::from(Path.as_str()));

			Dependencies.insert(
				Key.as_str(),

				toml_edit::Item::Value(toml_edit::Value::InlineTable(Entry)),
			);
		}
	}

	Ok(Document.to_string())
}

use std::{collections::BTreeMap, path::Path};
