//! # Derive::DTO::Derive::Read::Read_Families: Read and validate the Common family manifest.
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Result<Family_Manifest, String>`: build the Common
//!   family manifest from the typed family table and refuse an empty name or
//!   source, a duplicate family name, a missing source file, a family with no
//!   structs and an empty output path.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Derive::Read`; the parent module owns the shared
//!   contract.

/// Read and validate the Common family manifest.
///
/// # Errors
///
/// Returns a structural refusal.
pub fn Fn(LandRoot:&Path) -> Result<Family_Manifest, String> {
	let Manifest = Family_Manifest {
		Schema:Schema,
		Families:Family_Table.to_vec(),
	};

	let mut Names:BBTreeSet<&str> = BBTreeSet::new();

	for Family in &Manifest.Families {
		if Family.Name.is_empty() || Family.Source.is_empty() {
			return Err(String::from(
				"Common DTO family table: family has an empty name or source",
			));
		}

		if !Names.insert(Family.Name) {
			return Err(format!(
				"Common DTO family table: duplicate family `{}`",
				Family.Name
			));
		}

		if !LandRoot.join(Family.Source).is_file() {
			return Err(format!(
				"Common DTO family table: family `{}` source `{}` is missing",
				Family.Name, Family.Source
			));
		}

		if Family.Structs.is_empty() {
			return Err(format!(
				"Common DTO family table: family `{}` declares no structs",
				Family.Name
			));
		}

		if Family.Outputs.Sky.is_empty() || Family.Outputs.Mountain.is_empty() {
			return Err(format!(
				"Common DTO family table: family `{}` has an empty output path",
				Family.Name
			));
		}
	}

	drop(Names);

	Ok(Manifest)
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use crate::Derive::DTO::Manifest::{
	Family::{Const as Family_Table, Struct as Family},
	Family_Manifest::{Schema, Struct as Family_Manifest},
};
