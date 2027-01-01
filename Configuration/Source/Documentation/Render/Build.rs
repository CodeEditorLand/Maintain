//! # Documentation::Render::Build: One tree: incremental per-crate render
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Target) -> ErrorResultType<Outcome>`: render one Element
//!   tree through the per-crate target-dir cache (`Render::Crate::Fn`):
//!   unchanged crates and shared files are reused from the verified cache, only
//!   missed crates are rendered with cargo target selection and the shared
//!   memory-aware `--jobs` bound, and `_headers` is restored through
//!   `Header::Fn` after a successful render.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Render`; the parent module owns the shared
//!   contract and `Crate` owns the per-crate cache, target discovery and render
//!   plan.

/// One tree: incremental per-crate render through the target-dir cache.
pub fn Fn(
	LandRoot: &Path,
	Target: &DocumentationScope,
) -> ErrorResultType<crate::Documentation::Render::Outcome::Struct> {
	crate::Documentation::Render::Crate::Fn(LandRoot, Target)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::DocumentationCore::Scope::DocumentationScope;
