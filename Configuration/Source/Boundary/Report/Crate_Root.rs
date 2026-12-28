//! # Boundary::Report::Crate_Root: resolve the Maintain crate root
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> PathBuf`: resolves the Maintain crate root from either
//!   LandRoot or MaintainRoot.
//!
//! ## Limits
//!
//! - Falls back to `LandRoot` when `Element/Maintain` is not a directory.

/// Resolve the Maintain crate root from either LandRoot or MaintainRoot.
pub(in crate::Boundary) fn Fn(LandRoot:&Path) -> PathBuf {

	let Candidate = LandRoot.join("Element/Maintain");

	match Candidate.is_dir() {
		true => Candidate,

		false => LandRoot.to_path_buf(),
	}
}

use std::path::{Path, PathBuf};
