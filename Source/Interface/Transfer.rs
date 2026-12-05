//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Transfer.rs
//=============================================================================//
// Module: Transfer
//
// Brief Description: One tree copied into another, and what would change.
//
// WHY THIS EXISTS:
// ================
//
// A transfer is decided before it is performed: which files the source
// holds, and which of them the destination does not already carry byte for
// byte. Holding both trees and the file list together means the plan that
// is printed is the set of copies the next command makes, so a dry run and
// the run it describes cannot disagree.
//
// WHAT IT REFUSES:
// ================
//
// - A deletion: the plan names files to write and never files to remove,
//   so a destination that holds extra files is left alone.
// - A digest: sameness is byte equality of the two files, so no hash can
//   claim two different files are the same.
// - Behaviour: walking, comparing and copying live under `Function`.
//
// Exports: `TransferPlan`, the entry shape; its relations are the children.
//=============================================================================//

use std::path::PathBuf;

/// One file a transfer would carry.
pub mod File;

/// One tree copied into another, and what would change.
#[derive(Debug, Clone)]
pub struct TransferPlan {
	/// The tree the files are read from.
	pub Source:PathBuf,

	/// The tree the files are written into.
	pub Destination:PathBuf,

	/// Every file the source holds, sorted by its relative path.
	pub Files:Vec<File::File>,
}
