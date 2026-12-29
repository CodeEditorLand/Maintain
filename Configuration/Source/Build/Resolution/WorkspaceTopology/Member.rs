//! # WorkspaceTopology::Member: root Cargo workspace membership and excluded Element research assets
//!
//! ## Contract
//!
//! - `Read(Root) -> Result<Workspace, String>`: parses the root `Cargo.toml`
//!   `[workspace]` table's `members` and `exclude` path lists.
//! - `Exclude_List(Root) -> Vec<String>`: the root `[workspace] exclude`
//!   paths; a missing or unparseable manifest yields an empty list.
//! - `Excludes(Excluded, Relative) -> bool`: whether a Land-relative POSIX
//!   path equals or lies below an excluded path at a path boundary.
//! - `Excludes_Path(Root, Excluded, At) -> bool`: the same check for a path
//!   below `Root`.
//! - `Element_Directories(Root) -> Vec<PathBuf>`: sorted non-hidden direct
//!   child directories of `Root/Element` that are not excluded from the Cargo
//!   workspace; excluded research assets such as a retained `Element/Water`
//!   tree are skipped by every Element scanner and template writer.
//! - `MUST` derive exclusion only from the root manifest's `[workspace]
//!   exclude` list; no hard-coded Element name list lives here.
//! - `MUST` treat `Element/Water` as excluding `Element/Water` and every path
//!   below it, never `Element/Waterfall`.
//!
//! ## Limits
//!
//! - Path-list matching only; Cargo glob patterns in `exclude` are compared as
//!   literal path segments, matching the topology collector.
//! - Does not walk crates or read member manifests; crate discovery stays in
//!   `Collect`.

/// Root `[workspace]` path declarations.
pub struct Workspace {
	/// `[workspace] members` entries verbatim.
	pub Members:Vec<String>,

	/// `[workspace] exclude` entries verbatim.
	pub Excluded:Vec<String>,
}

/// Parse the root `Cargo.toml` `[workspace] members` and `exclude` lists.
pub fn Read(Root:&Path) -> Result<Workspace, String> {
	let Manifest_Path = Root.join(super::Contract::Cargo_Manifest_Relative);

	let Text = std::fs::read_to_string(&Manifest_Path)
		.map_err(|Why| format!("read Cargo.toml: {Why}"))?;

	let Value:toml::Value = toml::from_str(&Text)
		.map_err(|Why| format!("parse Cargo.toml: {Why}"))?;

	let Workspace_Table = Value
		.as_table()
		.and_then(|Each| Each.get("workspace"))
		.and_then(|Each| Each.as_table())
		.ok_or_else(|| String::from("Cargo.toml has no [workspace] table"))?;

	Ok(Workspace {
		Members:String_List(Workspace_Table.get("members")),
		Excluded:String_List(Workspace_Table.get("exclude")),
	})
}

/// The root `[workspace] exclude` paths; an absent or unparseable manifest
/// yields an empty list.
pub fn Exclude_List(Root:&Path) -> Vec<String> {
	Read(Root).map(|Workspace| Workspace.Excluded).unwrap_or_default()
}

/// Whether a Land-relative POSIX path equals or lies below an excluded path.
pub fn Excludes(Excluded:&[String], Relative:&str) -> bool {
	let Normalized = Normalize(Relative);

	if Normalized.is_empty() {
		return false;
	}

	Excluded.iter().any(|Each| {
		let Entry = Normalize(Each);

		!Entry.is_empty()
			&& (Normalized == Entry
				|| Normalized.starts_with(&format!("{Entry}/")))
	})
}

/// Whether a path below `Root` is excluded from the Cargo workspace.
pub fn Excludes_Path(Root:&Path, Excluded:&[String], At:&Path) -> bool {
	Excludes(Excluded, &Relative_Path(Root, At))
}

/// Land-relative POSIX path for `At` below `Root`.
pub fn Relative_Path(Root:&Path, At:&Path) -> String {
	At.strip_prefix(Root)
		.unwrap_or(At)
		.to_string_lossy()
		.replace('\\', "/")
}

/// Sorted non-hidden direct child directories of `Root/Element` that are not
/// excluded from the Cargo workspace.
pub fn Element_Directories(Root:&Path) -> Vec<PathBuf> {
	let Excluded = Exclude_List(Root);

	let Element_Root = Root.join("Element");

	let Ok(Entries) = std::fs::read_dir(&Element_Root) else {
		return Vec::new();
	};

	let mut Directories:Vec<PathBuf> = Vec::new();

	for Entry in Entries.flatten() {
		let Ok(File_Type) = Entry.file_type() else {
			continue;
		};

		if !File_Type.is_dir() {
			continue;
		}

		let File_Name = Entry.file_name();

		let Some(Name) = File_Name.to_str() else {
			continue;
		};

		if Name.starts_with('.') {
			continue;
		}

		if Excludes(&Excluded, &format!("Element/{Name}")) {
			continue;
		}

		Directories.push(Entry.path());
	}

	Directories.sort();

	Directories
}

fn String_List(Value:Option<&toml::Value>) -> Vec<String> {
	Value
		.and_then(|Each| Each.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(String::from))
				.collect()
		})
		.unwrap_or_default()
}

fn Normalize(Path:&str) -> String {
	let Mutated = Path.replace('\\', "/");

	let Trimmed = Mutated.trim_start_matches("./");

	Trimmed.trim_end_matches('/').to_string()
}

use std::path::{Path, PathBuf};
