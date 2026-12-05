
//! # Runtime::Root::Resolve: find the Land root
//!
//! ## What this is
//!
//! Walks up from the crate's own location until it finds the directory that
//! owns `Policy.json`, and returns that directory.
//!
//! ## Why it exists
//!
//! Every path Land reads or writes is relative to the Land root, and the
//! binary may be started from anywhere: a debug build inside the tree, a
//! release build beside it, a script from a subdirectory. Resolving the root
//! once means no verb guesses a relative path or trusts the working
//! directory.
//!
//! ## What it refuses
//!
//! - A working-directory assumption: the crate's own location is tried
//!   first, and the working directory only when that is unknown.
//! - A partial match: the walk stops at the first directory that holds the
//!   policy file, and the root is that directory, never its parent.
//! - A silent fallback: reaching the file system root without the marker is
//!   a refusal, not the current directory.
//!
//! Implementation detail: `Marker` names the file whose presence marks the
//! root, and `Fn` is its only reader.

use std::path::PathBuf;

use crate::Runtime::Error::{Enum, Result::Type};

/// The file whose presence marks the Land root.
const Marker:&str = "Policy.json";

/// Walk up from the crate's own location until the Land root is found.
pub fn Fn() -> Type<PathBuf> {
	let Start = std::env::var_os("CARGO_MANIFEST_DIR")
		.map(PathBuf::from)
		.map(|Path| Path.join("..").join(".."))
		.or_else(|| std::env::current_dir().ok())
		.ok_or_else(|| {
			Enum::Refused("no starting directory is known".to_string())
		})?;

	let mut Candidate = Start.canonicalize().map_err(Enum::IO)?;

	loop {
		if Candidate.join(Marker).is_file() {
			return Ok(Candidate);
		}

		match Candidate.parent() {
			Some(Parent) => Candidate = Parent.to_path_buf(),

			None => {
				return Err(Enum::Refused(format!(
					"no {} above {}",
					Marker,
					Start.display()
				)));
			}
		}
	}
}
