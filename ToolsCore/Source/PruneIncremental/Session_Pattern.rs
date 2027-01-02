//! # ToolsCore::PruneIncremental::Session_Pattern: one authored prune constant
//!
//! ## Contract
//!
//! - `Const`: the former `PruneIncremental::Session_Pattern` value verbatim.
//!
//! ## Limits
//!
//! - Constant leaf only.

/// Session directory pattern: `<crate>-<hash>-<mode>`.
pub const Const: &str = r"^(.*)-([0-9a-z]{8,})-([a-z0-9_]+)$";


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
