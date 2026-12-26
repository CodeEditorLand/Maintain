//! # Gate::Check::Surface::Services_Parity: The authored Services manifest and the committed `Services.d.ts` agree:
//!
//! ## Contract
//!
//! - `Fn`: The authored Services manifest and the committed `Services.d.ts`
//!   agree:
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.

/// The authored Services manifest and the committed `Services.d.ts` agree:
/// every interface and `CelServicesProbe` bag key has exactly one manifest row
/// and vice versa, every fact reference resolves by ID, module, line and
/// `SourceSHA256`, every `FactMember` exists in its upstream schema, and no
/// interface or bag key repeats.
pub fn Fn() -> Result<(), String> {

	let LandRoot =
		crate::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Manifest = crate::Codegen::Generator::Services::Read::Fn(&LandRoot)
		.map_err(|Each| Each.to_string())?;

	let (Services, Schemas) =
		crate::Codegen::Generator::Services::Facts::Fn(&LandRoot)
			.map_err(|Each| Each.to_string())?;

	crate::Codegen::Generator::Services::Check::Validate::Fn(
		&Manifest, &Services, &Schemas,
	)?;

	let Text = std::fs::read_to_string(LandRoot.join(&Manifest.Source))
		.map_err(|Each| {
			format!("services parity {}: {Each}", Manifest.Source)
		})?;

	let Declared =
		crate::Codegen::Generator::Services::Inspect::Interfaces::Fn(&Text);

	let Keys = crate::Codegen::Generator::Services::Inspect::BagKeys::Fn(&Text);

	let mut Manifest_Names:std::collections::BTreeMap<&str, usize> =
		std::collections::BTreeMap::new();

	for Row in &Manifest.Interfaces {
		*Manifest_Names.entry(Row.Name.as_str()).or_default() += 1;
	}

	let mut File_Names:std::collections::BTreeMap<&str, usize> =
		std::collections::BTreeMap::new();

	for Name in &Declared {
		*File_Names.entry(Name.as_str()).or_default() += 1;
	}

	for (Name, Count) in &Manifest_Names {
		if *Count != 1 {
			return Err(format!(
				"manifest lists interface {Name} {Count} times"
			));
		}
	}

	for (Name, Count) in &File_Names {
		if *Count != 1 {
			return Err(format!(
				"Services.d.ts declares interface {Name} {Count} times"
			));
		}

		if Manifest_Names.get(*Name).copied() != Some(1) {
			return Err(format!(
				"Services.d.ts interface {Name} has no manifest row"
			));
		}
	}

	for (Name, _) in &Manifest_Names {
		if !File_Names.contains_key(*Name) {
			return Err(format!(
				"manifest interface {Name} is absent from Services.d.ts"
			));
		}
	}

	let Bag = Manifest
		.Interfaces
		.iter()
		.find(|Each| Each.Kind == "Bag")
		.ok_or_else(|| String::from("manifest has no bag row"))?;

	let mut Bag_Manifest:std::collections::BTreeMap<&str, usize> =
		std::collections::BTreeMap::new();

	for Key in &Bag.BagKeys {
		*Bag_Manifest.entry(Key.Name.as_str()).or_default() += 1;
	}

	let mut Bag_File:std::collections::BTreeMap<&str, usize> =
		std::collections::BTreeMap::new();

	for Key in &Keys {
		*Bag_File.entry(Key.as_str()).or_default() += 1;
	}

	for (Name, Count) in &Bag_Manifest {
		if *Count != 1 {
			return Err(format!("manifest lists bag key {Name} {Count} times"));
		}
	}

	for (Name, Count) in &Bag_File {
		if *Count != 1 {
			return Err(format!(
				"Services.d.ts declares bag key {Name} {Count} times"
			));
		}

		if Bag_Manifest.get(*Name).copied() != Some(1) {
			return Err(format!(
				"Services.d.ts bag key {Name} has no manifest row"
			));
		}
	}

	for (Name, _) in &Bag_Manifest {
		if !Bag_File.contains_key(*Name) {
			return Err(format!(
				"manifest bag key {Name} is absent from Services.d.ts"
			));
		}
	}

	Ok(())
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
