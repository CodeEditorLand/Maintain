//! # Manifest::Cargo::Text: the text a `Cargo.toml` holds right now
//!
//! ## Contract
//!
//! - `Fn(File) -> String`: join `File.Lines` with `\n`.
//! - `MUST` compute from the current lines, so edits since the read are
//!   included.
//!
//! ## Limits
//!
//! - Does not re-render or normalise the document; the result is the bytes the
//!   lines hold.
//!
//! Because: a write may touch the disk only when the text actually changed.

/// The text the file holds as its lines stand now.
pub fn Fn(File:&File::Struct) -> String { File.Lines.join("\n") }

use crate::Manifest::Cargo::File;
