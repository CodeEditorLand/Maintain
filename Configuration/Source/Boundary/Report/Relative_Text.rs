//! # Boundary::Report::Relative_Text: slash-normalised relative path
//!
//! ## Contract
//!
//! - `Fn(Root, Path) -> String`: relative path with forward slashes from
//!   `Root`.
//!
//! ## Limits
//!
//! - Returns `Path` unchanged when it is not under `Root`.

/// Relative path with forward slashes from `Root`.
pub(in crate::Boundary) fn Fn(Root:&Path, Path:&Path) -> String {

	Hosted::Path::Slash::Fn(
		&Path.strip_prefix(Root).unwrap_or(Path).to_string_lossy(),
	)
}

use std::path::Path;
