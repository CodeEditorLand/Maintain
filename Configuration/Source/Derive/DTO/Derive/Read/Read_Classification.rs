//! # Derive::DTO::Derive::Read::Read_Classification: Read the Mountain classification manifest.
//!
//! ## Contract
//!
//! - `Fn`: Read the Mountain classification manifest.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Derive::Read`; the parent module owns the shared contract.

/// Read the Mountain classification manifest.
///
/// # Errors
///
/// Returns the read or parse error.
pub fn Fn(LandRoot:&Path) -> Result<Classification, String> {
	let At = LandRoot.join(Classification_Path);

	let Text = std::fs::read_to_string(&At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Manifest:Classification = serde_json::from_str(&Text)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	if Manifest.Schema != 1 {
		return Err(format!(
			"{}: schema {} is not 1",
			At.display(),
			Manifest.Schema
		));
	}

	Ok(Manifest)
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::DTO::Contract::Classification_Path::Const as Classification_Path;

use crate::Derive::DTO::Manifest::Classification::Struct as Classification;
