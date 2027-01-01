//! # DeriveDTO::DTO::Parse::Parse_Families: Parse every family tree into raw items.
//!
//! ## Contract
//!
//! - `Fn`: Parse every family tree into raw items.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Parse`; the parent module owns the shared
//!   contract.

/// Parse every family tree into raw items.
pub fn Fn(
	LandRoot:&Path,

	Manifest:&Family_Manifest,
) -> Result<Vec<Raw_Family>, String> {

	let mut Out:Vec<Raw_Family> = Vec::new();

	for Family in &Manifest.Families {
		let File = LandRoot.join(&Family.Source);

		let Dir = match File.file_stem().and_then(|Each| Each.to_str()) {
			Some(Stem) => {
				File.parent().unwrap_or_else(|| Path::new("")).join(Stem)
			},

			None => {
				File.parent().unwrap_or_else(|| Path::new("")).to_path_buf()
			},
		};

		let mut Items:Vec<Raw_Item> = Vec::new();

		let mut Imports:BBTreeMap<String, BBTreeMap<String, Vec<String>>> =
			BBTreeMap::new();

		Parse_File(
			&Family.Name,

			&File,

			&Dir,

			&[],

			&mut Items,

			&mut Imports,

			0,
		)?;

		if Items.is_empty() {
			return Err(format!(
				"family `{}` declares no DTO items",

				Family.Name
			));
		}

		Out.push(Raw_Family {
			Name:Family.Name.to_string(),
			Outputs:Family.Outputs,
			Items,
			Imports,
		});
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::DTO::{
	Manifest::{
		Family::ManifestFamilyRow as Family,
		Family_Manifest::ManifestFamily_Manifest as Family_Manifest,
		Outputs::ManifestOutputs as Outputs,
	},
	Parse::Parse_File::Fn as Parse_File,
	Raw::{
		Raw_Family::RawRaw_Family as Raw_Family,
		Raw_Item::RawRaw_Item as Raw_Item,
	},
};
