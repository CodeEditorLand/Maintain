//! # Test::DTOManifest::Manifest::ClassificationManifestCoversEverySerdeSite: Every Mountain serde derive appears exactly once in the classification.

/// Every Mountain serde derive appears exactly once in the classification.
#[test]
fn ClassificationManifestCoversEverySerdeSite() {

	let Root = crate::Support::RepoRoot::Fn();

	let Manifest = DTO::Derive::Read::Read_Classification::Fn(&Root)
		.expect("DTO classification");

	assert_eq!(Manifest.Schema, 1, "classification manifest schema");

	let mut Seen:BBTreeMap<(String, String), &'static str> = BBTreeMap::new();

	for Each in &Manifest.Mapped {
		assert!(!Each.Path.is_empty(), "mapped Path is non-empty");

		assert!(!Each.Struct.is_empty(), "mapped Struct is non-empty");

		assert!(!Each.Common.is_empty(), "mapped Common is non-empty");

		assert!(!Each.Mode.is_empty(), "mapped Mode is non-empty");

		assert!(
			Seen.insert(
				(Each.Path.to_string(), Each.Struct.to_string()),

				"Mapped"
			)
			.is_none(),

			"duplicate DTO site: {}::{}",

			Each.Path,

			Each.Struct
		);
	}

	for Each in &Manifest.Pending {
		assert!(!Each.Path.is_empty(), "pending Path is non-empty");

		assert!(!Each.Struct.is_empty(), "pending Struct is non-empty");

		assert!(!Each.Family.is_empty(), "pending Family is non-empty");

		assert!(!Each.Missing.is_empty(), "pending Missing is non-empty");

		assert!(!Each.Owner.is_empty(), "pending Owner is non-empty");

		assert!(
			Seen.insert(
				(Each.Path.to_string(), Each.Struct.to_string()),

				"Pending"
			)
			.is_none(),

			"duplicate DTO site: {}::{}",

			Each.Path,

			Each.Struct
		);
	}

	for Each in &Manifest.Allow {
		assert!(!Each.Path.is_empty(), "allow Path is non-empty");

		assert!(!Each.Struct.is_empty(), "allow Struct is non-empty");

		assert!(!Each.Reason.is_empty(), "allow Reason is non-empty");

		assert!(
			Seen.insert(
				(Each.Path.to_string(), Each.Struct.to_string()),

				"Allow"
			)
			.is_none(),

			"duplicate DTO site: {}::{}",

			Each.Path,

			Each.Struct
		);
	}

	let Sites = crate::Support::MountainSites::Fn(&Root);

	assert!(!Sites.is_empty(), "Mountain source has serde derives");

	let mut SiteCounts:BBTreeMap<(String, String), usize> = BBTreeMap::new();

	for Site in &Sites {
		*SiteCounts.entry(Site.clone()).or_default() += 1;
	}

	for (Site, Count) in &SiteCounts {
		assert_eq!(
			*Count, 1,
			"duplicate serde derive site in source: {}::{}",

			Site.0, Site.1
		);

		assert!(
			Seen.contains_key(Site),

			"serde derive site missing from the DTO classification: {}::{}",

			Site.0,

			Site.1
		);
	}

	for (Site, Bucket) in &Seen {
		assert!(
			SiteCounts.contains_key(Site),

			"stale DTO classification entry ({Bucket}): {}::{}",

			Site.0,

			Site.1
		);
	}

	println!(
		"DTO manifest: {} serde sites (Mapped {}, Pending {}, Allow {})",

		Sites.len(),

		Manifest.Mapped.len(),

		Manifest.Pending.len(),

		Manifest.Allow.len()
	);
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use DeriveDTO::DTO;
