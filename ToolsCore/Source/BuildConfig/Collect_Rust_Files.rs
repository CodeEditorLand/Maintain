//! # ToolsCore::BuildConfig::Collect_Rust_Files: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Collect_Rust_Files` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Collect every `.rs` file under `Directory` as a `/`-separated
/// Land-relative path.
pub(super) fn Fn(Directory: &Path, Out: &mut Vec<String>, Root: &Path) {
	let mut Paths: Vec<PathBuf> = Hosted::Walk::Entries::Fn(Directory);

	Paths.sort();

	for Path in Paths {
		if Path.is_dir() {
			Collect_Rust_Files(&Path, Out, Root);

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		if let Some(Relative) = Hosted::Path::Relative::Fn(Root, &Path) {
			Out.push(Relative);
		}
	}
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
