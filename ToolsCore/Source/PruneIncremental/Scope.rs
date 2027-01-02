//! # ToolsCore::PruneIncremental::Scope: the cleanup scope enum and selection helpers
//!
//! ## Contract
//!
//! - `Enum`: the former `Scope` enum and `impl Scope` methods verbatim (`Label` public, `Includes_*` pub(super)).
//!
//! ## Limits
//!
//! - Scope vocabulary only.

pub enum Enum {
	/// Reclaim stale Cargo incremental sessions beyond `--Keep` per crate.
	#[value(name = "Incremental")]
	Incremental,

	/// Reclaim entries under `<TargetDir>/tmp`.
	#[value(name = "Temp")]
	Temp,

	/// Reclaim `<TargetDir>/build-reactor` rebuildable caches.
	#[value(name = "Cache")]
	Cache,

	/// Reclaim incremental sessions, target temp entries and rebuildable
	/// caches.
	#[value(name = "All")]
	All,
}

impl Enum {
	/// The canonical operation name used in reports and messages.
	pub fn Label(self) -> &'static str {
		match self {
			Enum::Incremental => "Incremental",

			Enum::Temp => "Temp",

			Enum::Cache => "Cache",

			Enum::All => "All",
		}
	}

	pub(super) fn Includes_Incremental(self) -> bool {
		matches!(self, Enum::Incremental | Enum::All)
	}

	pub(super) fn Includes_Temp(self) -> bool { matches!(self, Enum::Temp | Enum::All) }

	pub(super) fn Includes_Cache(self) -> bool {
		matches!(self, Enum::Cache | Enum::All)
	}
}


use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
