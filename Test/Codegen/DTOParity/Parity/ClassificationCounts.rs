//! # Test::Codegen::DTOParity::Parity::ClassificationCounts: the classification counts are exact

/// The classification counts and serde-site coverage are exact.
#[test]
fn Fn() {
	let Root = crate::Support::RepoRoot::Fn();

	let Manifest = Derive::DTO::Derive::Read::Read_Classification::Fn(&Root)
		.expect("classification");

	assert_eq!(Manifest.Mapped.len(), 21, "Mapped rows");

	assert_eq!(Manifest.Pending.len(), 65, "Pending rows");

	assert_eq!(Manifest.Allow.len(), 26, "Allow rows");

	let Sites = Derive::DTO::Derive::Surface::Mountain_Sites::Fn(&Root);

	assert_eq!(Sites.len(), 112, "Mountain serde derive sites");

	let mut Seen:BTreeSet<(String, String)> = BTreeSet::new();

	for Row in &Manifest.Mapped {
		assert!(!Row.Path.is_empty() && !Row.Struct.is_empty());

		assert!(!Row.Common.is_empty() && !Row.Mode.is_empty());

		assert!(Root.join(&Row.Path).is_file());

		assert!(
			Seen.insert((Row.Path.to_string(), Row.Struct.to_string())),
			"duplicate mapped site: {}::{}",
			Row.Path,
			Row.Struct
		);
	}

	for Row in &Manifest.Pending {
		assert!(!Row.Path.is_empty() && !Row.Struct.is_empty());

		assert!(!Row.Family.is_empty(), "pending Family");

		assert!(!Row.Missing.is_empty(), "pending Missing");

		assert!(!Row.Owner.is_empty(), "pending Owner");

		assert!(Root.join(&Row.Path).is_file());

		assert!(
			Seen.insert((Row.Path.to_string(), Row.Struct.to_string())),
			"duplicate pending site: {}::{}",
			Row.Path,
			Row.Struct
		);
	}

	for Row in &Manifest.Allow {
		assert!(!Row.Path.is_empty() && !Row.Struct.is_empty());

		assert!(!Row.Reason.is_empty(), "allow Reason");

		assert!(Root.join(&Row.Path).is_file());

		assert!(
			Seen.insert((Row.Path.to_string(), Row.Struct.to_string())),
			"duplicate allow site: {}::{}",
			Row.Path,
			Row.Struct
		);
	}

	let Site_Set:BTreeSet<(String, String)> = Sites.into_iter().collect();

	assert_eq!(Seen, Site_Set, "classification equals the serde sites");
}

use std::{collections::BTreeSet, path::PathBuf};

use LibraryMaintain::{Derive, Gate};
