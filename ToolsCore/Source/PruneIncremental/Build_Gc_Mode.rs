//! # ToolsCore::PruneIncremental::Build_Gc_Mode: one public prune leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Build_Gc_Mode` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// The effective `LAND_BUILD_GC` mode; unset means `Off`.
pub fn Fn() -> Build_Gc_Mode {
	Build_Gc_Mode_From_Value(
		Hosted::Environment::Read::String("LAND_BUILD_GC").as_deref(),
	)
}


use super::Build_Gc_Mode_From_Value::Fn as Build_Gc_Mode_From_Value;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
