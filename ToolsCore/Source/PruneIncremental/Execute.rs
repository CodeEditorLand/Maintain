//! # ToolsCore::PruneIncremental::Execute: one public prune leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Execute` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Print the report (human text or `--JSON`) and return the process exit code.
pub fn Fn(Root: &Path, Options: &Options) -> i32 {
	let Report = Run_Report(Root, Options);

	if Options.JSON {
		match Render_JSON(&Report) {
			Ok(Text) => println!("{Text}"),

			Err(Cause) => {
				eprintln!("error: cannot encode clean report: {Cause}");

				return 1;
			},
		}
	} else {
		Print_Report(&Report, Options);
	}

	Report.ExitCode
}


use super::Run_Report::Fn as Run_Report;
use super::Render_JSON::Fn as Render_JSON;
use super::Print_Report::Fn as Print_Report;
use super::Options::Struct as Options;
use super::Report::Struct as Report;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
