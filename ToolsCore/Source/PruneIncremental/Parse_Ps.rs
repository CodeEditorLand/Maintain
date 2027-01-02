//! # ToolsCore::PruneIncremental::Parse_Ps: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Parse_Ps` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Parse `ps -A -o pid=,comm=` rows into watched process labels, excluding
/// `OwnPID`. Pure for deterministic tests.
#[cfg(not(windows))]
pub(super) fn Fn(Text: &str, OwnPID: u32) -> Vec<String> {
	let Watched = ["cargo", "rustc", "maintain", "rest"];

	let mut Found = Vec::new();

	for Line in Text.lines() {
		let mut Parts = Line.trim().splitn(2, char::is_whitespace);

		let Some(PID) = Parts.next().and_then(|Each| Each.parse::<u32>().ok())
		else {
			continue;
		};

		if PID == OwnPID {
			continue;
		}

		let Command = Parts.next().unwrap_or("").trim();

		let Name = Command.rsplit('/').next().unwrap_or("").to_lowercase();

		if Watched.contains(&Name.as_str()) {
			Found.push(format!("{name}({pid})", name = Name, pid = PID));
		}
	}

	Found
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
