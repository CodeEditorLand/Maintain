
//! # Manifest::Cargo::Write: put the edited lines back on disk
//!
//! ## What this is
//!
//! The one write of a `Cargo.toml`: compare the current text against the
//! text the caller captured, and touch the file only when they differ.
//!
//! ## Why it exists
//!
//! A version pass opens every manifest it can see and changes very few of
//! them. Comparing first is what keeps the tree untouched for the rest, so
//! a review of the bump sees only the files that really moved.
//!
//! ## What it refuses
//!
//! - A blind write: identical text is not written, and the answer says so.
//! - A swallowed failure: a write error is a manifest error carrying the
//!   path, never a silent success.
//! - A second renderer: the text comes from the lines, so the bytes on disk
//!   are the bytes the editor produced.

use std::fs;

use crate::Manifest::CargoFile;
use crate::Runtime::Error::{Enum, Result::Type};

/// Write the file back, and report whether the text changed.
pub fn Fn(File:&CargoFile::Struct, Original:&str) -> Type<bool> {
	let Next = crate::Manifest::Cargo::Text::Fn(File);

	if Next == Original {
		return Ok(false);
	}

	fs::write(&File.Path, Next).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", File.Path.display(), Cause))
	})?;

	Ok(true)
}
