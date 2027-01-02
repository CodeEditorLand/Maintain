//! # ToolsCore::PruneIncremental::Parse_Windows_Tasklist: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Parse_Windows_Tasklist` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Parse `tasklist /FO CSV /NH` rows into watched process labels, excluding
/// `OwnPID`. Pure so the self-exclusion rule is testable without spawning
/// anything.
pub(super) fn Fn(Text: &str, OwnPID: u32) -> Vec<String> {
	let Watched = ["cargo.exe", "rustc.exe", "maintain.exe", "rest.exe"];

	let mut Found = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if Trimmed.is_empty() {
			continue;
		}

		let mut Columns = Trimmed.trim_matches('"').split("\",\"");

		let Name = Columns.next().unwrap_or("").to_lowercase();

		if !Watched.contains(&Name.as_str()) {
			continue;
		}

		let PID =
			Columns.next().and_then(|Each| Each.trim().parse::<u32>().ok());

		if PID == Some(OwnPID) {
			continue;
		}

		Found.push(match PID {
			Some(PID) => format!("{Name}({PID})"),

			None => Name,
		});
	}

	Found
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
