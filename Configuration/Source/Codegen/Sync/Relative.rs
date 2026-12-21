//! # Codegen::Sync::Relative: one path relative to the Land root
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, At:&Path) -> String`: return `At` with `LandRoot`
//!   stripped, or the full display when it is outside the root.
//! - `MUST` strip the prefix rather than slice the string (mechanism:
//!   `Path::strip_prefix`).
//!
//! ## Limits
//!
//! - Does not canonicalise either path; the caller passes paths from the same
//!   walk root.

use std::path::Path;

/// One path relative to the Land root.
pub fn Fn(LandRoot:&Path, At:&Path) -> String {
	match At.strip_prefix(LandRoot) {
		Ok(Rest) => Rest.display().to_string(),

		Err(_) => At.display().to_string(),
	}
}
