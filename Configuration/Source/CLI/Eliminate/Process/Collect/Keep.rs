//! # CLI::Eliminate::Process::Collect::Keep: whether the walk may enter one directory name
//!
//! ## Contract
//!
//! - `Fn(Name:&str) -> bool`: whether the walk may enter one directory name.

/// Whether the walk may enter one directory name.
pub(super) fn Fn(Name:&str) -> bool {

	crate::Runtime::Walk::Skip::Keep::Fn(Name)
}
