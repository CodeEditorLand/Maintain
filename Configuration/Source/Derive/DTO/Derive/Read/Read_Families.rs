//! # Derive::DTO::Derive::Read::Read_Families: Read and validate the Common family manifest.
//!
//! ## Contract
//!
//! - `Fn`: Read and validate the Common family manifest.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Derive::Read`; the parent module owns the shared contract.

/// Read and validate the Common family manifest.
///
/// # Errors
///
/// Returns the read or parse error, or a structural refusal.
pub fn Fn(LandRoot:&Path) -> Result<Family_Manifest, String> {
	let At = LandRoot.join(Family_Manifest_Path);

	let Text = std::fs::read_to_string(&At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Manifest:Family_Manifest = serde_json::from_str(&Text)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	if Manifest.Schema != 1 {
		return Err(format!(
			"{}: schema {} is not 1",
			At.display(),
			Manifest.Schema
		));
	}

	let mut Names:BTreeSet<&str> = BTreeSet::new();

	for Family in &Manifest.Families {
		if Family.Name.is_empty() || Family.Source.is_empty() {
			return Err(format!(
				"{}: family has an empty name or source",
				At.display()
			));
		}

		if !Names.insert(Family.Name.as_str()) {
			return Err(format!(
				"{}: duplicate family `{}`",
				At.display(),
				Family.Name
			));
		}

		if !LandRoot.join(&Family.Source).is_file() {
			return Err(format!(
				"{}: family `{}` source `{}` is missing",
				At.display(),
				Family.Name,
				Family.Source
			));
		}

		if Family.Structs.is_empty() {
			return Err(format!(
				"{}: family `{}` declares no structs",
				At.display(),
				Family.Name
			));
		}

		if Family.Outputs.Sky.is_empty() || Family.Outputs.Mountain.is_empty() {
			return Err(format!(
				"{}: family `{}` has an empty output path",
				At.display(),
				Family.Name
			));
		}
	}

	Ok(Manifest)
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::DTO::Contract::Family_Manifest_Path::Const as Family_Manifest_Path;

use crate::Derive::DTO::Manifest::Family::Struct as Family;

use crate::Derive::DTO::Manifest::Outputs::Struct as Outputs;

use crate::Derive::DTO::Manifest::Family_Manifest::Struct as Family_Manifest;
