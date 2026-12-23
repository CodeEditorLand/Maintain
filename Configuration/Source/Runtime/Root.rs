//! # Runtime::Root: find the Land root
//!
//! ## Contract
//!
//! - `Fn() -> Type<PathBuf>`: starts at `MAINTAIN_ROOT`, or the working
//!   directory when that is unset, canonicalizes it without a Windows verbatim
//!   prefix (`\\?\`), and walks up to the first directory that holds `Marker`.
//! - `MUST` return the first directory holding `Marker`, never its parent.
//! - `MUST NOT` read `CARGO_MANIFEST_DIR`: the answer depends on where the
//!   binary is started, not on this crate's depth in the tree.
//! - Refuses a start that is neither `MAINTAIN_ROOT` nor a readable working
//!   directory (mechanism: `Enum::Refused` in `Fn`).
//! - Refuses a walk that reaches the file-system root without `Marker`
//!   (mechanism: `Enum::Refused` in the `None` parent arm).
//!
//! ## Limits
//!
//! - Does not verify that `Marker` is a workspace manifest; it checks only that
//!   the file exists.
//!
//! Implementation detail: `Marker` names the file whose presence marks the
//! root, and `Fn` is its only reader. The marker is the workspace manifest
//! only the Land root owns; `Policy.json` was retired, and a per-crate file
//! such as `Cargo.toml` would stop the walk inside an Element.

use std::path::PathBuf;

use crate::Runtime::Error::{Enum, Result::Type};

/// The file whose presence marks the Land root.
const Marker:&str = "pnpm-workspace.yaml";

/// Walk up from `MAINTAIN_ROOT`, or the working directory, until the Land
/// root is found.
///
/// # Errors
///
/// Returns `Enum::Refused` when neither `MAINTAIN_ROOT` nor the working
/// directory names a start, or when the walk reaches the file-system root
/// without `Marker`; returns `Enum::IO` when the start cannot be
/// canonicalized.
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

	let mut Candidate = dunce::canonicalize(&Start).map_err(Enum::IO)?;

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
