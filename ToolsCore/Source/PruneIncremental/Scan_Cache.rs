//! # ToolsCore::PruneIncremental::Scan_Cache: one helper leaf of incremental prune
//!
//! ## Contract
//!
//! - `Fn`: the former `PruneIncremental::Scan_Cache` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::PruneIncremental` router; prune behavior is unchanged.

/// Scan `<TargetDir>/build-reactor` as one rebuildable cache candidate.
pub(super) fn Fn(TargetDir: &Path) -> Option<SectionReport> {
	let Cache = TargetDir.join("build-reactor");

	if !Is_Real_Dir(&Cache) {
		return None;
	}

	let Bytes = DirBytes(&Cache);

	let Mtime = Mtime_Ms(&Cache);

	let Candidate = Candidate {
		Kind: "cache".to_string(),

		Profile: None,

		Crate: None,

		Mode: None,

		Name: "build-reactor".to_string(),

		Bytes,

		MtimeMs: Mtime,

		Path: Cache.to_string_lossy().to_string(),

		Selected: false,

		Removed: false,

		Parent: TargetDir.to_path_buf(),

		Full: Cache.clone(),

		IsDirectory: true,
	};

	Some(SectionReport {
		Kind: "cache".to_string(),

		Profile: None,

		Path: Cache.to_string_lossy().to_string(),

		Candidates: vec![Candidate],

		..Default::default()
	})
}


use super::Is_Real_Dir::Fn as Is_Real_Dir;
use super::Mtime_Ms::Fn as Mtime_Ms;
use super::DirBytes::Fn as DirBytes;
use super::Candidate::Struct as Candidate;
use super::SectionReport::Struct as SectionReport;

use std::{
	path::{Path, PathBuf},
	time::UNIX_EPOCH,
};

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
