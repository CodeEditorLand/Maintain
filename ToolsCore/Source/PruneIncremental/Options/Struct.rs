//! # ToolsCore::PruneIncremental::Options::Struct: one Options row (struct + Default impl)
//!
//! ## Contract
//!
//! - `Struct`: the former `Options` struct and Default impl, docs and pub fields verbatim.
//!
//! ## Limits
//!
//! - Row data only; the `Options` router declares its siblings.

/// One `Maintain Clean` request.
#[derive(Debug, Clone)]
pub struct Struct {
	pub Scope: Scope,

	pub Apply: bool,

	pub Force: bool,

	pub Keep: usize,

	pub TargetDir: Option<PathBuf>,

	pub Profile: Option<String>,

	pub Budget: Option<u64>,

	pub JSON: bool,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			Scope: Scope::Incremental,

			Apply: false,

			Force: false,

			Keep: 1,

			TargetDir: None,

			Profile: None,

			Budget: None,

			JSON: false,
		}
	}
}

use super::super::Scope::Enum as Scope;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
