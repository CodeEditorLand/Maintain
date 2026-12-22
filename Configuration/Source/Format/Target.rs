//! # Format::Target: one file and the one pass that owns it
//!
//! ## Contract
//!
//! - `Struct`: one resolved `Path` paired with the `Kind` pass that owns it.
//! - `MUST` name one pass per target so a batch handed to a program cannot mix
//!   languages (mechanism: one `Kind` field).
//! - Refuses a relative path, a second kind and a status (mechanism: fields are
//!   only `PathBuf` and `Kind::Enum`).
//!
//! ## Limits
//!
//! - Does not enforce that `Path` is absolute or that `Kind` is a pass a
//!   program will run; the type only stores the pair.
//! - Does not record whether the file changed or was skipped; `Outcome` owns
//!   that.
//!
//! Because: a pass is handed exactly the files it owns, so no formatter
//! filters a shared list and no file is claimed by two passes of one kind.

use std::path::PathBuf;

/// One file and the one pass that owns it.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The file the walk resolved.
	pub Path:PathBuf,

	/// The pass that owns it.
	pub Kind:crate::Format::Kind::Enum,
}
