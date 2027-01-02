//! # ToolsCore::PruneIncremental::Schema_Tag: one authored prune constant
//!
//! ## Contract
//!
//! - `Const`: the former `PruneIncremental::Schema_Tag` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Schema tag printed by `Maintain Clean --JSON`.
pub const Const: &str = "land.maintain-clean/v1";


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
