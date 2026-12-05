
//! # Manifest::NPM: parse and rewrite the entries of a `package.json`
//!
//! ## What this is
//!
//! The strict-JSON reader for one `package.json`. `Entries`, `SetVersion`
//! and `Write` are the reader's companions: the flattened declarations, the
//! one-value edit, and the serialisation back to disk.
//!
//! ## Why it exists
//!
//! A `package.json` is JSON, so it has no comments and no formatting worth
//! preserving beyond indentation. That makes the honest rewrite a parse, one
//! value changed, and a serialisation with the indentation the repository
//! already uses - a tab here - plus the trailing newline a text file is
//! expected to end with. Re-serialising also normalises whatever key order
//! the parser produced, which is the form the formatter in this tree emits.
//!
//! ## What it refuses
//!
//! - A lenient parse: strict JSON only. A JSON5 manifest is answered with
//!   none, so a file carrying comments is reported as unreadable instead of
//!   being rewritten into a form its author never wrote.
//! - A new declaration: an entry is written only where the block already
//!   declares the package, so a rewrite cannot add a dependency.
//! - A blind write: the file is written only when the text actually
//!   changed, so a pass that decided nothing leaves the tree untouched.

use std::{fs, path::Path};

use crate::Manifest::NPMFile;
use crate::Runtime::Error::{Enum, Result::Type};

pub mod Entries;
pub mod SetVersion;
pub mod Write;

/// Read one `package.json`, or none when it is not strict JSON.
pub fn Fn(At:&Path) -> Type<Option<NPMFile::Struct>> {
	let Text = fs::read_to_string(At).map_err(|Cause| {
		Enum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	match serde_json::from_str::<serde_json::Value>(&Text) {
		Ok(Data) => Ok(Some(NPMFile::Struct {
			Path: At.to_path_buf(),
			Text,
			Data,
		})),

		Err(_) => Ok(None),
	}
}
