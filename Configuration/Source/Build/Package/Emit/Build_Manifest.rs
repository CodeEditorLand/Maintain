//! # Build::Package::Emit::Build_Manifest: build one package manifest
//!
//! ## Contract
//!
//! - `Fn(Source, Plan, Created_At)`: delegate to
//!   `Build_Manifest_With::Fn` with no known digests.
//!
//! ## Limits
//!
//! - Builder only; writing lives in `Write_Manifest::Fn`.

/// Build one manifest from the typed package source, the canonical plan and the
/// copied tree.
pub fn Fn(
	Source: &Package_Source,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,

	Created_At: &str,
) -> Result<Package_Manifest, String> {
	super::Build_Manifest_With::Fn(Source, Plan, Created_At, None)
}

use crate::Build::Package::Schema::{Package_Manifest, Package_Source};
