
//! # Repository::Report: everything one repository reports about itself
//!
//! ## What this is
//!
//! One repository, every path that differs, and every submodule it
//! declares, held as one value.
//!
//! ## Why it exists
//!
//! The `Status` operation answers three questions about one repository at
//! once: which repository this is, which paths differ, and which submodules
//! it declares. Returning them together means a caller prints one coherent
//! block instead of interleaving three lists, and a declared but absent
//! submodule is visible beside the changes rather than in a separate pass.
//!
//! ## What it refuses
//!
//! - A tree-wide shape: this is one repository's report, so a caller can
//!   print it as soon as it is complete.
//! - A total: counting is the caller's business, because a count without
//!   the rows it counts is not a report.
//! - A handle: every field is a value the walk already produced.

/// Everything one repository reports about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The repository this report describes.
	pub Repository:crate::Repository::Struct,

	/// Every path that differs, sorted by path.
	pub Changes:Vec<crate::Repository::Change::Struct>,

	/// Every submodule the repository declares.
	pub Submodules:Vec<crate::Repository::Submodule::Struct>,
}
