//! # ToolsCore::BuildConfig::Walk_Crate_Directories: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Walk_Crate_Directories` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Walk crate directories: a child counts as a crate when it carries a
/// `Cargo.toml` (and is not a nested workspace); excluded prefixes prune the
/// subtree, so documentation and node_modules trees are never walked.
pub(super) fn Fn(
	Root: &Path,

	Directory: &Path,

	Excluded: &[String],

	Out: &mut Vec<String>,

	Is_Root: bool,
) {
	if !Is_Root && !Directory.join("Cargo.toml").is_file() {
		return;
	}

	if !Directory.starts_with(Root) {
		return;
	}

	let Relative_Text = Hosted::Path::Relative_Or::Fn(Root, Directory);

	if Hosted::Workspace::Excludes(Excluded, &Relative_Text) {
		return;
	}

	if !Is_Root {
		if let Ok(Text) =
			Hosted::Scan::File::Text(&Directory.join("Cargo.toml"))
		{
			if toml::from_str::<toml::Value>(&Text)
				.ok()
				.and_then(|Each| Each.get("workspace").cloned())
				.is_some()
			{
				return;
			}
		}

		Out.push(Relative_Text);
	}

	let mut Paths: Vec<PathBuf> = Hosted::Walk::Entries::Fn(Directory);

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			Walk_Crate_Directories(Root, &Path, Excluded, Out, false);
		}
	}
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
