//! # ToolsCore::PruneIncremental::Trash_Directory: one authored prune constant
//!
//! ## Contract
//!
//! - `Const`: the former `PruneIncremental::Trash_Directory` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Trash directory under the target directory used by two-phase deletion.
pub const Const: &str = ".land-clean-trash";


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
