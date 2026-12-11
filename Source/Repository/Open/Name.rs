//! # Repository::Open::Name: the directory name a report prints
//!
//! ## What this is
//!
//! The last component of a work tree, or the whole path when there is no
//! file name to take.
//!
//! ## Why it exists
//!
//! A report line names the repository, not its full path, because the path
//! is already the line's address. One definition keeps every verb's
//! `Target.Name` the same word.
//!
//! ## What it refuses
//!
//! - An empty name: a path with no final component falls back to its whole
//!   rendering rather than printing nothing.
//!
//! Implementation detail: `Fn` is the only function here.

use std::path::Path;

/// The directory name a report prints for a work tree.
pub fn Fn(At:&Path) -> String {
	At.file_name()
		.map(|Part| Part.to_string_lossy().into_owned())
		.unwrap_or_else(|| At.display().to_string())
}
