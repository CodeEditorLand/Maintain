//! # ToolsCore::BuildConfig::Build_Script_Watch_Violations: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Build_Script_Watch_Violations` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Scan every member build script, its `Configuration/Build` helpers, the
/// Mountain composition emitters and the shared build-script emitters for
/// absent-path or over-broad watches.
pub(super) fn Fn(
	Root: &Path,

	Members: &[String],
) -> Vec<String> {
	let mut Files: Vec<String> = Vec::new();

	for Member in Members {
		let Some(Manifest) = Member_Manifest(Root, Member) else {
			continue;
		};

		let Build = Manifest
			.get("package")
			.and_then(|Each| Each.get("build"))
			.and_then(|Each| Each.as_str());

		let Relative = match Build {
			Some("false") => None,

			Some(Path) => Some(format!("{Member}/{Path}")),

			None => {
				let Default = format!("{Member}/build.rs");

				Root.join(&Default).is_file().then_some(Default)
			},
		};

		let Some(Build) = Relative else {
			continue;
		};

		if !Root.join(&Build).is_file() {
			continue;
		}

		Files.push(Build.clone());

		if let Some(Configuration) = Path::new(&Build).parent() {
			let Helpers = Root.join(Configuration).join("Build");

			Collect_Rust_Files(&Helpers, &mut Files, Root);
		}
	}

	for Directory in WATCH_EMITTER_DIRECTORIES {
		Collect_Rust_Files(&Root.join(Directory), &mut Files, Root);
	}

	Collect_Rust_Files(
		&Root.join("Element/Mountain/Composition/Configuration/Source"),
		&mut Files,
		Root,
	);

	Files.sort();

	Files.dedup();

	let mut Out: Vec<String> = Vec::new();

	for Relative in Files {
		if Relative.contains("/Test/")
			|| Relative.contains("/Tests/")
			|| Relative.ends_with("Tests.rs")
			|| Relative.ends_with("Test.rs")
		{
			continue;
		}

		let Ok(Text) = Hosted::Scan::File::Text(&Root.join(&Relative)) else {
			continue;
		};

		Watch_Source_Violations(&Relative, &Text, &mut Out);
	}

	Out
}


use super::Member_Manifest::Fn as Member_Manifest;
use super::Collect_Rust_Files::Fn as Collect_Rust_Files;
use super::Watch_Source_Violations::Fn as Watch_Source_Violations;
use super::Watch_Emitter_Directories::Const as WATCH_EMITTER_DIRECTORIES;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
