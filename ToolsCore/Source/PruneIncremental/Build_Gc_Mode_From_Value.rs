//! # ToolsCore::PruneIncremental::Build_Gc_Mode_From_Value: one public prune leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Build_Gc_Mode_From_Value` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Parse `LAND_BUILD_GC`; unknown values stay off (the safe default).
pub fn Fn(Value: Option<&str>) -> Build_Gc_Mode {
	match Value.map(|Each| Each.trim().to_ascii_lowercase()).as_deref() {
		None | Some("") | Some("0") | Some("off") | Some("false")
		| Some("no") => Build_Gc_Mode::Off,

		Some("dry-run") | Some("dryrun") | Some("report") => {
			Build_Gc_Mode::DryRun
		},

		Some("1") | Some("on") | Some("true") | Some("yes") | Some("apply")
		| Some("both") => Build_Gc_Mode::Apply,

		Some(_) => Build_Gc_Mode::Off,
	}
}


use super::Build_Gc_Mode::Fn as Build_Gc_Mode;
use super::Gc_Mode::Enum as Build_Gc_Mode;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
