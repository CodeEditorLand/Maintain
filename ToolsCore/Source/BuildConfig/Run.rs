//! # ToolsCore::BuildConfig::Run: one public build-configuration checker leaf
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Run` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Print the standalone `Tools BuildConfig` report and return its exit code.
pub fn Fn(Root: &Path) -> i32 {
	let Report = Check(Root);

	let mut Passed = 0usize;

	let mut Failed = 0usize;

	for Result in &Report.Results {
		if Result.Level == ::ValidateModel::Report::Level::Pass {
			Passed += 1;

			println!("PASS {}", Result.Check);
		}
	}

	for Result in &Report.Results {
		if Result.Level == ::ValidateModel::Report::Level::Error {
			Failed += 1;

			if Result.Detail.is_empty() {
				eprintln!("FAIL {}", Result.Check);
			} else {
				eprintln!("FAIL {} :: {}", Result.Check, Result.Detail);
			}
		}
	}

	println!("\n{Passed} passed, {Failed} failed");

	match Failed {
		0 => 0,

		_ => 1,
	}
}


use super::Check::Fn as Check;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
