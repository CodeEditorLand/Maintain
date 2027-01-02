//! # ToolsCore::PruneIncremental::Run_Report: one public prune leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Run_Report` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Run `Maintain Clean` against the real process probe.
pub fn Fn(Root: &Path, Options: &Options) -> Report {
	Run_With_Probe(Root, Options, &|| ActiveProcesses())
}


use super::Run_With_Probe::Fn as Run_With_Probe;
use super::ActiveProcesses::Fn as ActiveProcesses;
use super::Options::Struct as Options;
use super::Report::Struct as Report;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
