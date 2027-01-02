//! # ToolsCore::PruneIncremental::Display_Limit: one authored prune constant
//!
//! ## Contract
//!
//! - `Const`: the former `PruneIncremental::Display_Limit` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Human-output display cap only; deletion and JSON never use this cap.
pub(super) const Const: usize = 20;


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
