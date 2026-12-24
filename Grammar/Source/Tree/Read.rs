//! # Grammar::Tree::Read: the recursive `.rs` scan under a Source directory
//!
//! ## Contract
//!
//! - `IsIdentifier::Fn`, `WalkModuleTree::Fn`, `SurfaceRows::Fn`,
//!   `SameSurface::Fn`: derive the module tree, the surface ids and the file
//!   watches.
//!
//! ## Limits
//!
//! - One category router of `Grammar::Tree`; each leaf owns one function.

pub(crate) mod IsIdentifier;

pub(crate) mod SameSurface;

pub(crate) mod SurfaceRows;

pub(crate) mod WalkModuleTree;
