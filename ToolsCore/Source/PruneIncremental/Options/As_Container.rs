//! # ToolsCore::PruneIncremental::Options::As_Container: wrap one Options row as a Notice row
//!
//! ## Contract
//!
//! - `As_Container`: the former `impl Options` method verbatim.
//!
//! ## Limits
//!
//! - One leaf of `Options`.

impl super::Struct::Struct {
	/// Wraps this cleanup request as one canonical Container row.
	pub fn As_Container(&self) -> OptionsContainer {
		OptionsContainer::From_Body(
			format!("PruneOptions:{}", self.Scope.Label()),
			self.clone(),
		)
	}
}


use super::Type::Type as OptionsContainer;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
