//! # Boundary::Report::Relative_Text: slash-normalised relative path
//!
//! ## Contract
//!
//! - `Fn(Root, Path) -> String`: relative path with forward slashes from
//!   `Root`.
//!
//! ## Limits
//!
//! - Returns the full slash-normalised `Path` when it is not under `Root`.

/// Relative path with forward slashes from `Root`.
pub(crate) fn Fn(Root: &Path, Path: &Path) -> String {
	Hosted::Path::Relative_Or::Fn(Root, Path)
}

use std::path::Path;
