//! # Test::DTOManifest::Manifest::MappedCommonTargetsExist: Every mapped Common target names a declared family and struct.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use LibraryMaintain::Derive::DTO;

/// Every mapped Common target names a declared family and struct.
#[test]
fn Fn() {
	let Root = crate::Support::RepoRoot::Fn();

	let Families = DTO::Derive::Read::Read_Families::Fn(&Root).expect("Common DTO manifest");

	let Manifest = DTO::Derive::Read::Read_Classification::Fn(&Root).expect("DTO classification");

	assert_eq!(Manifest.Schema, 1, "classification manifest schema");

	for Each in &Manifest.Mapped {
		assert!(!Each.Path.is_empty(), "mapped Path is non-empty");

		assert!(!Each.Struct.is_empty(), "mapped Struct is non-empty");

		assert!(!Each.Mode.is_empty(), "mapped Mode is non-empty");

		assert!(
			Root.join(&Each.Path).is_file(),
			"mapped source missing: {}",
			Each.Path
		);

		let Parts:Vec<&str> = Each.Common.split("::").collect();

		assert!(
			Parts.len() >= 3 && Parts[1] == "DTO",
			"mapped Common target must be Family::DTO::Struct: {}",
			Each.Common
		);

		let Family = Families
			.Families
			.iter()
			.find(|Candidate| Candidate.Name == Parts[0])
			.unwrap_or_else(|| {
				panic!("mapped Common family missing: {}", Each.Common)
			});

		let Target = Parts[2..].join("::");

		assert!(
			Family.Structs.iter().any(|Struct| Struct == &Target),
			"mapped Common struct missing: {}",
			Each.Common
		);
	}
}
