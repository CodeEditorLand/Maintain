
//! # Manifest::Cargo::Text: the text a `Cargo.toml` holds right now
//!
//! ## What this is
//!
//! The file's lines joined back into the exact text it was read from.
//!
//! ## Why it exists
//!
//! A write is allowed to touch the disk only when the text actually
//! changed, so a caller captures this before it edits and hands the answer
//! back to the writer. Without it a pass that decided nothing would still
//! rewrite every manifest it opened.
//!
//! ## What it refuses
//!
//! - A re-rendering: the lines are joined, not serialised, so the answer is
//!   the bytes the file holds.
//! - A cached copy: the answer is computed from the lines as they stand
//!   now, so an edit made since the read is included.

use crate::Manifest::CargoFile;

/// The text the file holds as its lines stand now.
pub fn Fn(File:&CargoFile::Struct) -> String { File.Lines.join("\n") }
