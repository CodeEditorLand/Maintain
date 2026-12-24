//! # Derive::Implementation::Read::Read: Read one repository-relative text file.
//!
//! ## Contract
//!
//! - `Fn`: Read one repository-relative text file.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Read`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Read one repository-relative text file.
pub(crate) fn Fn(LandRoot:&Path, Relative:&str) -> Result<String, String> {
	let At = LandRoot.join(Relative);

	std::fs::read_to_string(&At).map_err(|Why| {
		format!("implementation: cannot read `{}`: {Why}", At.display())
	})
}
