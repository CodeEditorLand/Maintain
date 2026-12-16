//! # Runtime::Project: put a generated file on disk, and say whether it moved
//!
//! ## What this is
//!
//! One function: write a file's text, and answer whether the bytes changed.
//!
//! ## Why it exists
//!
//! A document that is generated lives beside the code that projects it, and
//! `include_str!` carries it into the binary as text. Projecting it means
//! writing that text to the path the build reads - and doing nothing when the
//! path already holds those bytes, so a rerun reports `skipped` instead of
//! claiming a write it did not make. One function, shared by every generator,
//! so two of them cannot disagree about what "already current" means.
//!
//! ## What it refuses
//!
//! - A blind write: identical bytes are left alone and reported as such.
//! - A swallowed failure: the path is in the error beside the cause.

use std::path::Path;

/// Write one generated file, and answer whether its bytes changed.
pub fn Write(At:&Path, Text:&str) -> Result<bool, String> {
	match std::fs::read_to_string(At) {
		Ok(Existing) if Existing == Text => Ok(false),

		_ => {
			std::fs::write(At, Text)
				.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

			Ok(true)
		},
	}
}
