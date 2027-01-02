//! # ToolsCore::PruneIncremental::Gc_Mode: whether the opt-in Maintain Build GC hook is active
//!
//! ## Contract
//!
//! - `Enum`: the former `Build_Gc_Mode` enum verbatim.
//!
//! ## Limits
//!
//! - Value vocabulary only.

/// Whether the opt-in `Maintain Build` GC hook is active.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {
	Off,

	DryRun,

	Apply,
}

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
