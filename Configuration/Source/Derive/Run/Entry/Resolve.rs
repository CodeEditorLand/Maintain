//! # Derive::Run::Entry::Resolve: The path a caller wrote, resolved against the Land root.
//!
//! ## Contract
//!
//! - `Fn`: The path a caller wrote, resolved against the Land root.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Entry`; the parent module owns the shared
//!   contract.

/// The path a caller wrote, resolved against the Land root.
pub(crate) fn Fn(LandRoot:&Path, Written:&str) -> PathBuf {

	let Candidate = Path::new(Written);

	match Candidate.is_absolute() {
		true => Candidate.to_path_buf(),

		false => LandRoot.join(Candidate),
	}
}

use std::path::{Path, PathBuf};
