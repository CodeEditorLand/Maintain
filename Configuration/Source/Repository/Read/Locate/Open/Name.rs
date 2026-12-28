//! # Repository::Read::Locate::Open::Name: the directory name a report prints
//!
//! ## Contract
//!
//! - `Fn(At: &Path) -> String`: return the last component of `At`, or the whole
//!   displayed path when there is no file name.
//! - `MUST` never return an empty string for a non-empty path (mechanism:
//!   `unwrap_or_else` fallback to `At.display()`).
//!
//! ## Limits
//!
//! - Does not normalise or validate `At`; an empty path yields an empty string.

/// The directory name a report prints for a work tree.
pub fn Fn(At:&Path) -> String {

	At.file_name()
		.map(|Part| Part.to_string_lossy().into_owned())
		.unwrap_or_else(|| At.display().to_string())
}

use std::path::Path;
