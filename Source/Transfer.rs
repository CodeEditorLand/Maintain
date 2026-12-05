//! # Transfer: one tree copied into another, and what would change
//!
//! ## What this is
//!
//! A transfer is decided before it is performed: which files the source
//! holds, and which of them the destination does not already carry byte for
//! byte. Holding both trees and the file list together means the plan that
//! is printed is the set of copies the next command makes, so a dry run and
//! the run it describes cannot disagree.
//!
//! ## Why it exists
//!
//! Moving documentation between trees is a copy that is safe to repeat: the
//! second run finds every file already equal and writes nothing. That only
//! holds if sameness is decided by content, so the family reads both sides,
//! compares bytes, and copies the files that actually differ.
//!
//! ## What it refuses
//!
//! - A deletion: the plan names files to write and never files to remove, so a
//!   destination that holds extra files is left alone.
//! - A timestamp: a file is copied because its bytes differ, not because its
//!   date does.
//! - A digest: sameness is byte equality of the two files, so no hash can claim
//!   two different files are the same.
//! - A write without a decision: the plan is built first and the verb refuses
//!   the copy when `--apply` is absent.
//! - Behaviour: walking, comparing and copying live under the child modules.
//!
//! Exports: `Struct`, the entry shape; its relations are the child modules.

use std::path::PathBuf;

pub mod Copy;

pub mod File;

/// One tree copied into another, and what would change.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The tree the files are read from.
	pub Source:PathBuf,

	/// The tree the files are written into.
	pub Destination:PathBuf,

	/// Every file the source holds, sorted by its relative path.
	pub Files:Vec<File::Struct>,
}
