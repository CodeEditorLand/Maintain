//! # Gate::Generation::At::Generation_Provenance_Freshness_Check_At: the provenance freshness check at an explicit root
//!
//! ## Contract
//!
//! - `Fn(LandRoot)`: verify provenance metadata and recorded digests below
//!   `LandRoot`; name the first finding with its exact regeneration step and
//!   the total count.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::At`; the parent module owns the shared
//!   contract.

/// Verify provenance metadata and recorded digests at an explicit root.
pub fn Fn(LandRoot:&Path) -> Result<(), String> {

	crate::Provenance::Check::Gate(LandRoot)
}

use std::path::{Path, PathBuf};
