//! # Runtime::Project: put a generated file on disk, and say whether it moved
//!
//! ## Contract
//!
//! - `Write(At:&Path, Text:&str) -> Result<bool, String>`: write `Text` to `At`
//!   through `Projective::File::Write_Changed`, creating missing parents, and
//!   return `Ok(true)` when the bytes changed or `Ok(false)` when the file
//!   already held them.
//! - `MUST` leave identical bytes untouched and return `Ok(false)` (mechanism:
//!   the delegated `Write_Changed`).
//! - `MUST` return `Err(String)` naming the path when creating a parent or
//!   writing fails (mechanism: the delegated `Result`).
//!
//! ## Limits
//!
//! - Does not render or derive the text; the caller supplies it.
//! - Does not report anything beyond the changed flag.

use std::path::Path;

/// Write one generated file, and answer whether its bytes changed.
///
/// # Errors
///
/// Returns `Err(String)` with the path and cause when a parent directory
/// cannot be created or the file cannot be written.
pub fn Write(At:&Path, Text:&str) -> Result<bool, String> {
	Projective::File::Write_Changed(At, Text)
}
