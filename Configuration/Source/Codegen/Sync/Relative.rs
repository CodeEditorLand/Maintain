//! # Codegen::Sync::Relative: one path relative to the Land root
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, At:&Path) -> String`: return `At` with `LandRoot`
//!   stripped, or the full path when it is outside the root, always with `/`
//!   separators so generated artifacts are identical on every operating system.
//! - `MUST` use the shared `Spatial::Path::Relative_Or::Fn` helper so the
//!   separator rule has one owner (mechanism: one call).
//!
//! ## Limits
//!
//! - Does not canonicalise either path; the caller passes paths from the same
//!   walk root.

/// One path relative to the Land root.
pub fn Fn(LandRoot:&Path, At:&Path) -> String {

	Spatial::Path::Relative_Or::Fn(LandRoot, At)
}

use std::path::Path;
