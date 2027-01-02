//! # Derivation::TestBuild::Check_Harness: one helper leaf of the test-build contract
//!
//! ## Contract
//!
//! - `Fn`: the former `TestBuild::Check_Harness` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Derivation::TestBuild` router; contract behavior is unchanged.

/// Validate Rest's staged harness list against the Sky harness directory.
pub(super) fn Fn(
	Root: &Path,

	Source: &str,

	Problems: &mut Vec<String>,
) -> (usize, usize) {
	let Staged = match Extract_String_Array(Source, "const Files") {
		Some(Files) if !Files.is_empty() => Files,

		_ => {
			Problems.push(String::from(
				"harness-list-unreadable: Rest Harness.rs declares no readable \
				 `Files` string array",
			));

			Vec::new()
		},
	};

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Name in &Staged {
		if !Seen.insert(Name.clone()) {
			Problems.push(format!(
				"harness-duplicate-entry: `{Name}` is listed twice by Rest \
				 Harness::Files"
			));
		}
	}

	for Required in REQUIRED_HARNESS {
		if !Seen.contains(*Required) {
			Problems.push(format!(
				"harness-required-missing: `{Required}` is required by the \
				 real-Mocha harness but not staged by Rest Harness::Files"
			));
		}
	}

	let Dir = Root.join(Harness_Dir_Relative);

	let Files = Hosted::Walk::FilesAnyResult::Fn(&Dir, &[]);

	if let Err(Why) = &Files {
		Problems.push(format!(
			"harness-directory-unreadable: {Harness_Dir_Relative}: {Why}"
		));
	} else if let Ok(Paths) = &Files {
		let Actual: Vec<String> = Paths
			.iter()
			.filter_map(|Path| Hosted::Path::Relative::Fn(&Dir, Path))
			.collect();

		let Present: BBTreeSet<String> = Actual
			.into_iter()
			.filter(|Name| !NOT_STAGED.contains(&Name.as_str()))
			.collect();

		for Name in &Staged {
			match std::fs::metadata(Dir.join(Name)) {
				Ok(Meta) if Meta.is_file() && Meta.len() > 0 => {},

				Ok(Meta) if Meta.is_file() => {
					Problems.push(format!(
						"harness-empty-asset: `{Name}` is zero bytes under \
					 {Harness_Dir_Relative}"
					))
				},

				Ok(_) => {
					Problems.push(format!(
						"harness-missing-asset: `{Name}` is listed by Rest \
					 Harness::Files but is not a file under \
					 {Harness_Dir_Relative}"
					))
				},

				Err(_) => {
					Problems.push(format!(
						"harness-missing-asset: `{Name}` is listed by Rest \
					 Harness::Files but absent from {Harness_Dir_Relative}"
					))
				},
			}
		}

		for Name in &Present {
			if !Seen.contains(Name) {
				Problems.push(format!(
					"harness-not-staged: `{Name}` exists under \
					 {Harness_Dir_Relative} but is not listed by Rest \
					 Harness::Files"
				));
			}
		}
	}

	let Vendor =
		Staged.iter().filter(|Name| Name.starts_with("vendor/")).count();

	(Staged.len(), Vendor)
}


use super::Extract_String_Array::Fn as Extract_String_Array;
use super::Harness_Dir_Relative::Const as Harness_Dir_Relative;
use super::Required_Harness::Const as REQUIRED_HARNESS;
use super::Not_Staged::Const as NOT_STAGED;

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::{
	Certificate::Invariant,
	Derivation::{
		Artifact,
		Certificate,
		Context,
		Domain as DerivationDomain,
		Error,
		Finding,
		Fingerprint,
		Machine,
		Severity,
	},
};
