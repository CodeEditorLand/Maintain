//! # Derive::DTO::Parse::Parse_Families: Parse every family tree into raw items.
//!
//! ## Contract
//!
//! - `Fn`: Parse every family tree into raw items.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Parse`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::DTO::Manifest::Family::Struct as Family;

use crate::Derive::DTO::Manifest::Outputs::Struct as Outputs;

use crate::Derive::DTO::Manifest::Family_Manifest::Struct as Family_Manifest;

use crate::Derive::DTO::Raw::Raw_Item::Struct as Raw_Item;

use crate::Derive::DTO::Raw::Raw_Family::Struct as Raw_Family;

use crate::Derive::DTO::Parse::Parse_File::Fn as Parse_File;

/// Parse every family tree into raw items.
pub(crate) fn Fn(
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

		let mut Imports:BTreeMap<String, BTreeMap<String, Vec<String>>> =
			BTreeMap::new();

		Parse_File(&Family.Name, &File, &Dir, &[], &mut Items, &mut Imports, 0);

		if Items.is_empty() {
			return Err(format!(
				"family `{}` declares no DTO items",
				Family.Name
			));
		}

		Out.push(Raw_Family {
			Name:Family.Name.clone(),
			Outputs:Family.Outputs.clone(),
			Items,
			Imports,
		});
	}

	Ok(Out)
}
