//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Git/Report.rs
//=============================================================================//
// Module: Report
//
// Brief Description: Everything one repository reports about itself.
//
// WHY THIS EXISTS:
// ================
//
// The `status` operation answers three questions about one repository at
// once: which repository this is, which paths differ, and which submodules
// it declares. Returning them together means a caller prints one coherent
// block instead of interleaving three lists, and a declared but absent
// submodule is visible beside the changes rather than in a separate pass.
//
// WHAT IT REFUSES:
// ================
//
// - A tree-wide shape: this is one repository's report, so a caller can
//   print it as soon as it is complete.
// - A total: counting is the caller's business, because a count without
//   the rows it counts is not a report.
// - A handle: every field is a value the walk already produced.
//=============================================================================//

use crate::Interface::Git::{
	Change::Change,
	Repository::Repository,
	Submodule::Submodule,
};

/// Everything one repository reports about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
	/// The repository this report describes.
	pub Repository:Repository,

	/// Every path that differs, sorted by path.
	pub Changes:Vec<Change>,

	/// Every submodule the repository declares.
	pub Submodules:Vec<Submodule>,
}
