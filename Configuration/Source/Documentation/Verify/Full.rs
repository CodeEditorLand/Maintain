//! # Documentation::Verify::Full: full verification bypassing the pass-outcome cache
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Targets) -> Type<()>`: runs the same per-tree renderer and
//!   `_headers` policy check as `Verify::Fn` without probing or recording the
//!   shared stage cache, for release/full verification.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Verify`; the parent module owns the shared
//!   contract.

/// Full verification bypassing the pass-outcome cache.
pub fn Fn(LandRoot:&Path, Targets:&[Scope::Struct]) -> Type<()> {
	super::Run(LandRoot, Targets, false)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;

use crate::Documentation::Scope;
