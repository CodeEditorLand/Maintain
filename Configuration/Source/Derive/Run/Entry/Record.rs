//! # Derive::Run::Entry::Record: The repository-relative path a projection records.
//!
//! ## Contract
//!
//! - `Fn`: The repository-relative path a projection records.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Run::Entry`; the parent module owns the shared
//!   contract.

/// The repository-relative path a projection records.
pub(crate) fn Fn(LandRoot:&Path, Source:&Path) -> String {

	Spatial::Path::Relative_Or::Fn(LandRoot, Source)
}

use std::path::{Path, PathBuf};
