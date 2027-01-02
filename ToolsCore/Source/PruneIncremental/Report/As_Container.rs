//! # ToolsCore::PruneIncremental::Report::As_Container: wrap one Report row as a Notice row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl Report` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of `Report`.

impl super::Struct::Struct {
	/// Wraps this cleanup report as one canonical Container row.
	pub fn As_Container(&self) -> ReportContainer {
		ReportContainer::From_Body(String::from("PruneReport"), self.clone())
	}
}


use super::Type::Type as ReportContainer;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
