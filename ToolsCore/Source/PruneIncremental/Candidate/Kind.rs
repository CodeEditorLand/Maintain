//! # ToolsCore::PruneIncremental::Candidate::Kind: canonical Notice kind for one Candidate row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Notice kind with the former columns and `super::Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro output only.

// Canonical prune-candidate Container kind (`Body = Candidate`).
Common::Define_Notice_Kind!(
	Kind,
	"PruneCandidate",
	super::Struct::Struct,
	Columns = [
		"Kind",
		"Profile",
		"Crate",
		"Mode",
		"Name",
		"Bytes",
		"MtimeMs",
		"Path",
		"Selected",
		"Removed",
		"Parent",
		"Full",
		"IsDirectory"
	],
	Validate = super::Validate::Fn
);

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
