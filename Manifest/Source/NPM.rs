//! # Manifest::NPM: parse and rewrite the entries of a `package.json`
//!
//! ## Contract
//!
//! - `Fn(At) -> Type<Option<File::NPMFileRow>>`: read a `package.json`; return
//!   `Some(File::NPMFileRow)` when it is strict JSON, `None` when it is not.
//! - `MUST` refuse a non-JSON manifest as `None` rather than rewriting it.
//! - Refuses a read failure as `Enum::Manifest` carrying the path (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not preserve formatting or key order beyond what serde emits on
//!   write.
//! - Does not add a declaration; `SetVersion` writes only where the block
//!   already declares the package.
//!
//! Because: a `package.json` is JSON, so an honest rewrite parses, edits one
//! value and serialises with tab indentation.

pub mod Entry;

pub mod File;

pub mod SetVersion;

pub mod Write;

/// Read one `package.json`, or none when it is not strict JSON.
///
/// # Errors
///
/// Returns `Enum::Manifest` carrying the path when the file cannot be read.
pub fn Fn(At: &Path) -> ErrorResultType<Option<File::NPMFileRow>> {

	let Text = fs::read_to_string(At).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!("{}: {}", At.display(), Cause))
	})?;

	match serde_json::from_str::<serde_json::Value>(&Text) {
		Ok(Data) => {
			Ok(Some(File::NPMFileRow { Data, Path: At.to_path_buf(), Text }))
		},

		Err(_) => Ok(None),
	}
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
