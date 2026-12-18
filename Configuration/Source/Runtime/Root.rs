//! # Runtime::Root: find the Land root
//!
//! ## What this is
//!
//! Walks up from `MAINTAIN_ROOT` - or the working directory when that is not
//! set - until it finds the directory that owns `pnpm-workspace.yaml`, and
//! returns that directory.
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
//! - A build-time path: `CARGO_MANIFEST_DIR` is not read. It exists only for a
//!   child cargo launches, and `../..` would encode this crate's depth in the
//!   tree - a moved crate would resolve a different root silently.
//! - A working-directory assumption: `MAINTAIN_ROOT` names the root when the
//!   working directory is not inside the tree.
//! - A partial match: the walk stops at the first directory that holds the
//!   marker file, and the root is that directory, never its parent.
//! - A silent fallback: reaching the file system root without the marker is a
//!   refusal, not the current directory.
//!
//! Implementation detail: `Marker` names the file whose presence marks the
//! root, and `Fn` is its only reader. The marker is the workspace manifest
//! only the Land root owns; `Policy.json` was retired, and a per-crate file
//! such as `Cargo.toml` would stop the walk inside an Element.

use std::path::PathBuf;

use crate::Runtime::Error::{Enum, Result::Type};

/// The file whose presence marks the Land root.
const Marker:&str = "pnpm-workspace.yaml";

/// Walk up from the crate's own location until the Land root is found.
pub fn Fn() -> Type<PathBuf> {
	// The caller says where to look, or the process does. `CARGO_MANIFEST_DIR`
	// is deliberately not consulted: it is set only for a child cargo launches,
	// it encodes this crate's depth in the tree (`../..`), and it makes the
	// answer depend on how the binary was started rather than where it is.
	// Walking up from the working directory already finds the root for every
	// invocation inside the tree; an explicit override covers the one case
	// where the working directory is outside it.
	let Start = std::env::var_os("MAINTAIN_ROOT")
		.map(PathBuf::from)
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
			},
		}
	}
}
