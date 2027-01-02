//! # Build::Package::Emit::Write_Manifest: write the package manifest and checksum files
//!
//! ## Contract
//!
//! - `Fn(Manifest)`: delegate to `Write_Manifest_With::Fn` with no known digests.
//!
//! ## Limits
//!
//! - Writer only; rendering and checksum rows stay with their owners.

/// Write the manifest and checksum files of one built package atomically.
pub fn Fn(Manifest: &Package_Manifest) -> Result<Outcome, String> {
	super::Write_Manifest_With::Fn(Manifest, None)
}

use crate::Build::Package::Schema::Package_Manifest;
use super::Outcome::Struct as Outcome;
