//! # Test::DTOManifest::Manifest::FamilyManifestIsWellFormed: The family manifest is structurally valid and every family source exists.

/// The family manifest is structurally valid and every family source exists.
#[test]
fn Fn() {

	let Root = crate::Support::RepoRoot::Fn();

	let Manifest = DTO::Derive::Read::Read_Families::Fn(&Root)
		.expect("Common DTO manifest");

	assert_eq!(Manifest.Schema, 1, "family manifest schema");

	let mut Names = BTreeSet::new();

	for Family in &Manifest.Families {
		assert!(!Family.Name.is_empty(), "family name is non-empty");

		assert!(
			Names.insert(Family.Name.clone()),

			"duplicate family name: {}",

			Family.Name
		);

		assert!(!Family.Source.is_empty(), "{} has a source", Family.Name);

		assert!(
			Root.join(&Family.Source).is_file(),

			"{} source missing: {}",

			Family.Name,

			Family.Source
		);

		assert!(!Family.Structs.is_empty(), "{} declares structs", Family.Name);

		let mut Structs = BTreeSet::new();

		for Struct in &Family.Structs {
			assert!(
				!Struct.is_empty(),

				"{} has an empty struct name",

				Family.Name
			);

			assert!(
				Structs.insert(Struct.clone()),

				"duplicate struct {Struct} in {}",

				Family.Name
			);
		}

		assert!(
			!Family.Outputs.Sky.is_empty(),

			"{} has a Sky output",

			Family.Name
		);

		assert!(
			!Family.Outputs.Mountain.is_empty(),

			"{} has a Mountain output",

			Family.Name
		);
	}
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use LibraryMaintain::Derive::DTO;
