//=============================================================================//
// File Path: Element/Maintain/Source/Function/Root.rs
//=============================================================================//
// Module: Root
//
// Brief Description: Resolve the Land root that every path is relative to.
//
// WHY THIS EXISTS:
// ================
//
// Every path Land reads or writes is relative to the Land root, and the
// binary may be started from anywhere: a debug build inside the tree, a
// release build beside it, a script from a subdirectory. This function
// finds the one directory that owns `Policy.json`, so no verb has to guess
// a relative path or trust the working directory.
//
// WHAT IT REFUSES:
// ================
//
// - A working-directory assumption: the crate's own location is tried
//   first, and the working directory only when that is unknown.
// - A partial match: the walk stops at the first directory that holds the
//   policy file, and the root is that directory, never its parent.
// - A silent fallback: when the walk reaches the file system root without
//   finding the marker, the answer is a refusal, not the current
//   directory.
//=============================================================================//

use std::path::PathBuf;

use crate::Interface::Error::{Error, Result};

/// The file whose presence marks the Land root.
const Marker:&str = "Policy.json";

/// Walk up from the crate's own location until the Land root is found.
pub fn Fn() -> Result<PathBuf> {
	let Start = std::env::var_os("CARGO_MANIFEST_DIR")
		.map(PathBuf::from)
		.map(|Path| Path.join("..").join(".."))
		.or_else(|| std::env::current_dir().ok())
		.ok_or_else(|| {
			Error::Refused("no starting directory is known".to_string())
		})?;

	let mut Candidate = Start.canonicalize().map_err(Error::Io)?;

	loop {
		if Candidate.join(Marker).is_file() {
			return Ok(Candidate);
		}

		match Candidate.parent() {
			Some(Parent) => Candidate = Parent.to_path_buf(),
			None => {
				return Err(Error::Refused(format!(
					"no {} above {}",
					Marker,
					Start.display()
				)));
			}
		}
	}
}
