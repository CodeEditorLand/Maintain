//! # ToolsCore::PruneIncremental::Options::Kind: canonical Notice kind for one Options row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Notice kind with the former columns and `super::Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro output only.

// Canonical prune-request Container kind (`Body = Options`).
Common::Define_Notice_Kind!(
	Kind,
	"PruneOptions",
	super::Struct::Struct,
	Columns = [
		"Scope",
		"Apply",
		"Force",
		"Keep",
		"TargetDir",
		"Profile",
		"Budget",
		"JSON"
	],
	Validate = super::Validate::Fn
);

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
