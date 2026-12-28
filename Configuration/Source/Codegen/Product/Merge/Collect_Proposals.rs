//! # Codegen::Product::Merge::Collect_Proposals: derive the API proposal grants from shipped built-in manifests
//!
//! ## Contract
//!
//! - `Collect(LandRoot:&Path) -> Type<Value>`: read every upstream built-in
//!   extension manifest under
//!   `Dependency/Microsoft/Dependency/Editor/extensions/*/package.json`,
//!   skip the directories the Rest `BuiltIn` exclusion family withholds,
//!   and return the `extensionEnabledApiProposals` object: each shipped
//!   built-in's `<publisher>.<name>` lowercased identifier mapped to its
//!   declared `enabledApiProposals`, sorted and deduplicated.
//! - `MUST` grant only proposals a shipped built-in declares: an extension
//!   without `enabledApiProposals` gets no entry, and an excluded or
//!   proprietary built-in gets none (mechanism: the Rest exclusion family and
//!   the per-manifest read).
//! - `MUST` be deterministic: directories and proposals are sorted, so the
//!   same manifests yield identical JSON (mechanism: sorted directory list,
//!   sorted proposal list and sorted map keys).
//! - Refuses an unreadable upstream extensions directory as `Enum::Manifest`
//!   naming the directory; a directory without a readable manifest is not an
//!   extension (for example upstream's `extensions/types`), so it is skipped
//!   like `Rest::Fact::Upstream::Contribution::Manifests`.
//!
//! ## Limits
//!
//! - Does not validate proposal names against `allApiProposals`; VS Code
//!   filters unknown names when it builds its proposed-API map.
//! - Does not read staged extension output: the upstream manifests are the
//!   source, and the Rest `BuiltIn` family decides which ones ship.
//! - Does not write `product.json`; `Merge::Fn` inserts the returned object.

/// Collect the `extensionEnabledApiProposals` map for the shipped built-ins.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the upstream extensions directory cannot be
/// read.
pub(super) fn Collect(LandRoot:&Path) -> Type<Value> {
	let Root = LandRoot.join(crate::Facts::Upstream_Root).join("extensions");

	let Excluded:Vec<String> = Rest::Exclude::Family::Fn()
		.into_iter()
		.filter(|Each| Each.Identity == "BuiltIn")
		.flat_map(|Each| {
			Each.Patterns.iter().map(|Pattern| {
				Pattern.trim_start_matches("/extensions/").to_string()
			})
		})
		.collect();

	let Entries = fs::read_dir(&Root).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", Root.display(), Cause))
	})?;

	let mut Directories:Vec<(String, PathBuf)> = Vec::new();

	for Entry in Entries.flatten() {
		let Directory = Entry.path();

		if !Directory.is_dir() {
			continue;
		}

		let Some(Name) = Directory
			.file_name()
			.and_then(|Each| Each.to_str())
			.map(str::to_string)
		else {
			continue;
		};

		if Name.starts_with('.') || Name == "node_modules" {
			continue;
		}

		if Excluded.iter().any(|Each| Each.as_str() == Name.as_str()) {
			continue;
		}

		Directories.push((Name, Directory));
	}

	Directories.sort_by(|A, B| A.0.cmp(&B.0));

	let mut Grants = Map::new();

	for (_, Directory) in Directories {
		let ManifestPath = Directory.join("package.json");

		let Some(Text) = fs::read_to_string(&ManifestPath).ok() else {
			continue;
		};

		let Some(Manifest) =
			serde_json::from_str::<Value>(&Text).ok()
		else {
			continue;
		};

		let Some(Publisher) =
			Manifest.get("publisher").and_then(Value::as_str)
		else {
			continue;
		};

		let Some(Name) = Manifest.get("name").and_then(Value::as_str)
		else {
			continue;
		};

		if Publisher.is_empty() || Name.is_empty() {
			continue;
		}

		let Enabled:Vec<String> = match Manifest.get("enabledApiProposals") {
			Some(Value::Array(Items)) => Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect(),

			Some(Value::Object(Members)) => Members.keys().cloned().collect(),

			_ => Vec::new(),
		};

		if Enabled.is_empty() {
			continue;
		}

		let mut Enabled = Enabled;

		Enabled.sort();

		Enabled.dedup();

		let Identifier = format!("{Publisher}.{Name}").to_ascii_lowercase();

		Grants.insert(
			Identifier,
			Value::Array(Enabled.into_iter().map(Value::String).collect()),
		);
	}

	Ok(Value::Object(Grants))
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use serde_json::{Map, Value};

use crate::Runtime::Error::{Enum, Result::Type};

#[cfg(test)]
mod Tests {
	use std::path::{Path, PathBuf};

	use serde_json::json;

	use super::Collect;

	fn land_root() -> PathBuf {
		Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
	}

	/// Every shipped built-in that declares `enabledApiProposals` is granted
	/// exactly those proposals: git can use `workspaceFolderLocations`, npm
	/// can use `terminalQuickFixProvider`, and the restored notebook and
	/// authentication built-ins keep their declared proposals.
	#[test]
	fn grants_declared_proposals_for_shipped_builtins() {
		let Grants = Collect(&land_root()).expect("collect proposals");

		let Map = Grants.as_object().expect("proposal map");

		let Git = Map
			.get("vscode.git")
			.expect("vscode.git granted")
			.as_array()
			.expect("git proposal array");

		assert!(
			Git.iter()
				.any(|Each| Each.as_str() == Some("workspaceFolderLocations")),
			"vscode.git must grant workspaceFolderLocations"
		);

		assert_eq!(
			Map.get("vscode.npm"),
			Some(&json!(["terminalQuickFixProvider"]))
		);

		assert_eq!(
			Map.get("vscode.ipynb"),
			Some(&json!(["diffContentOptions"]))
		);

		assert!(
			Map.get("vscode.github-authentication")
				.and_then(|Each| Each.as_array())
				.is_some_and(|Each| {
					Each.iter()
						.any(|Proposal| Proposal.as_str() == Some("authIssuers"))
				}),
			"vscode.github-authentication must grant authIssuers"
		);
	}

	/// Excluded or proprietary upstream built-ins receive no grant, and the
	/// derived map is deterministic across runs.
	#[test]
	fn omits_excluded_builtins_and_is_deterministic() {
		let First = Collect(&land_root()).expect("collect proposals");

		let Second = Collect(&land_root()).expect("collect proposals");

		assert_eq!(First, Second);

		let Map = First.as_object().expect("proposal map");

		for Excluded in [
			"github.copilot-chat",
			"vscode.github",
			"vscode.microsoft-authentication",
			"vscode.vscode-api-tests",
		] {
			assert!(
				!Map.contains_key(Excluded),
				"{Excluded} must not be granted"
			);
		}
	}
}
