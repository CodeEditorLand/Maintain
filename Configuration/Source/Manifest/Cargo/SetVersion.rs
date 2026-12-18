//! # Manifest::Cargo::SetVersion: write one version into one entry
//!
//! ## What this is
//!
//! One in-place replacement: the quoted version token on the line the entry
//! recorded, rewritten to the new version, pinned with `=` when either side
//! asks for it.
//!
//! ## Why it exists
//!
//! The scanner records a line, not a document, so the edit has to be the
//! same shape: find the token on that line and replace it. Doing it here
//! means the write cannot drift into re-serialising the file it was told to
//! leave alone.
//!
//! ## What it refuses
//!
//! - A guessed line: when the recorded line no longer holds the quoted version,
//!   the answer is a refusal, never a search elsewhere.
//! - An invented version: an entry with no version is refused, so a write
//!   cannot add one.
//! - A silent success: the caller learns from the answer whether the token was
//!   replaced.

use crate::Manifest::{CargoEntry, CargoFile};

/// Write one version into one entry, or refuse when the line disagrees.
pub fn Fn(
	File:&mut CargoFile::Struct,

	Entry:&CargoEntry::Struct,

	Version:&str,

	Exact:bool,
) -> bool {
	let Current = M!(Let_Some(Entry.Version.as_deref(), Current, {
		return false;
	}));

	let Desired = match Exact || Entry.Exact {
		true => format!("={}", Version),

		false => Version.to_string(),
	};

	let Line = M!(Let_Some(File.Lines.get_mut(Entry.Line), Line, {
		return false;
	}));

	let Quoted = format!("\"{}\"", Current);

	let At = M!(Let_Some(Line.find(&Quoted), At, {
		return false;
	}));

	Line.replace_range(At..At + Quoted.len(), &format!("\"{}\"", Desired));

	true
}
