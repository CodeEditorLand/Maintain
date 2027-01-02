//! # ToolsCore::PruneIncremental::SectionReport::Type: canonical Notice row type
//!
//! ## Contract
//!
//! - `Type`: `Common::Notice::Row` of the `SectionReport` Notice kind.
//!
//! ## Limits
//!
//! - Alias only.

/// Canonical Container row for one scanned cleanup scope.
pub type Type = Common::Notice::Row<Kind>;


use super::Kind::Kind;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
