//! # Test::Codegen::DTOParity::Parity::MappedTargetsResolve: Every Mapped target resolves to a declared Common item of the same kind.

use std::{collections::BTreeSet, path::PathBuf};

use LibraryMaintain::{Derive, Gate};

/// Every Mapped target resolves to a declared Common item of the same kind.
#[test]
fn Fn() {
	let Root = crate::Support::RepoRoot::Fn();

	let Project =
		Derive::DTO::Derive::Surface::Fn::Fn(&Root).expect("derived DTO project");

	for Row in &Project.Classification.Mapped {
		let Target = Derive::DTO::Derive::Surface::Common_Target::Fn(&Project, &Row.Common)
			.unwrap_or_else(|Why| panic!("{}: {Why}", Row.Common));

		let Mountain =
			Derive::DTO::Derive::Surface::Mountain_Item::Fn(&Root, &Row.Path, &Row.Struct)
				.unwrap_or_else(|Why| panic!("{}: {Why}", Row.Path));

		assert_eq!(
			Target.Kind, Mountain.Kind,
			"{} kind differs from {}",
			Row.Common, Row.Struct
		);

		assert!(
			Row.Mode == "Alias" || Row.Mode == "Adapt",
			"unknown mode: {}",
			Row.Mode
		);
	}
}
