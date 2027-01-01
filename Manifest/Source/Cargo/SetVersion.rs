//! # Manifest::Cargo::SetVersion: write one version into one entry
//!
//! ## Contract
//!
//! - `Fn(File, Entry, Version, Exact) -> bool`: replace the quoted version
//!   token on `Entry.Line` with `Version`, prefixing `=` when `Exact` or
//!   `Entry.Exact` asks for it; returns whether the token was replaced.
//! - `MUST` replace only the recorded line and only when it holds the entry's
//!   current quoted version.
//! - Refuses an entry with no version (`Entry.Version` is `None`), an
//!   out-of-range line, or a missing quoted token: returns `false` (mechanism:
//!   `Let_Some` matches).
//!
//! ## Limits
//!
//! - Does not add a version to an entry that had none, nor search other lines.
//! - Does not update `Entry.Version` or `Entry.Exact` after the edit.
//!
//! Because: the scanner records a line, so the edit finds the token on that
//! line instead of re-serialising.

/// Write one version into one entry, or refuse when the line disagrees.
pub fn Fn(
	File: &mut File::CargoFile,

	Entry: &Entry::CargoEntryRow,

	Version: &str,

	Exact: bool,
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

use crate::Cargo::{Entry, File};
