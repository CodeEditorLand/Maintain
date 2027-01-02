//! # ToolsCore::PruneIncremental::SectionReport::As_Container: wrap one SectionReport row as a Notice row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl SectionReport` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of `SectionReport`.

impl super::Struct::Struct {
	/// Wraps this section report as one canonical Container row.
	pub fn As_Container(&self) -> SectionReportContainer {
		SectionReportContainer::From_Body(
			format!("PruneSection:{}:{}", self.Kind, self.Path),
			self.clone(),
		)
	}
}


use super::Type::Type as SectionReportContainer;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
