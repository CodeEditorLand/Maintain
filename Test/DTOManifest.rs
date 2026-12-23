//! # Test::DTOManifest: the DTO manifests cover the Common shapes and every Mountain serde derive
//!
//! ## Contract
//!
//! - `FamilyManifestIsWellFormed`: `Element/Common/Configuration/DTO.json`
//!   parses with `Schema == 1`, declares unique family names, a source file
//!   that exists, non-empty unique `Structs`, and non-empty `Sky`/`Mountain`
//!   output paths.
//! - `MappedCommonTargetsExist`: every `Mapped.Common` target has the
//!   `Family::DTO::Struct` shape, names a declared family, and the family
//!   declares that struct.
//! - `ClassificationManifestCoversEverySerdeSite`: every serde derive site
//!   under `Element/Mountain/Configuration/Source/**/*.rs` appears exactly once
//!   across `Mapped`, `Pending` and `Allow`; no manifest entry is stale or
//!   duplicated; `Pending` entries carry non-empty `Missing` and `Owner`;
//!   `Allow` entries carry a non-empty `Reason`.
//! - `MUST NOT` accept a missing site, a duplicate site or a stale manifest
//!   entry (mechanism: `(Path, Struct)` set comparison against the scan).
//!
//! ## Limits
//!
//! - The scan reads `#[derive(...)]` attributes that name `Serialize` or
//!   `Deserialize` directly (including `serde::Serialize`); it does not
//!   evaluate macros or `cfg_attr`.
//! - Compares source sites only; `Codegen::DTO` output freshness is checked by
//!   `Gate::DTO_Parity`.
//!
//! Because: the classification manifest is the migration ledger; a serde
//! derive with no bucket would silently escape the DTO migration.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use LibraryMaintain::Derive::DTO;

/// The repository root, two levels above `Element/Maintain`.
fn RepoRoot() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Read every `(Path, Struct)` serde derive site under Mountain's Source tree.
fn MountainSites(Root:&Path) -> Vec<(String, String)> {
	DTO::Mountain_Sites(Root)
}

/// The family manifest is structurally valid and every family source exists.
#[test]
fn FamilyManifestIsWellFormed() {
	let Root = RepoRoot();

	let Manifest = DTO::Read_Families(&Root).expect("Common DTO manifest");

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

/// Every mapped Common target names a declared family and struct.
#[test]
fn MappedCommonTargetsExist() {
	let Root = RepoRoot();

	let Families = DTO::Read_Families(&Root).expect("Common DTO manifest");

	let Manifest = DTO::Read_Classification(&Root).expect("DTO classification");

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

/// Every Mountain serde derive appears exactly once in the classification.
#[test]
fn ClassificationManifestCoversEverySerdeSite() {
	let Root = RepoRoot();

	let Manifest = DTO::Read_Classification(&Root).expect("DTO classification");

	assert_eq!(Manifest.Schema, 1, "classification manifest schema");

	let mut Seen:BTreeMap<(String, String), &'static str> = BTreeMap::new();

	for Each in &Manifest.Mapped {
		assert!(!Each.Path.is_empty(), "mapped Path is non-empty");

		assert!(!Each.Struct.is_empty(), "mapped Struct is non-empty");

		assert!(!Each.Common.is_empty(), "mapped Common is non-empty");

		assert!(!Each.Mode.is_empty(), "mapped Mode is non-empty");

		let Key = (Each.Path.clone(), Each.Struct.clone());

		assert!(
			Seen.insert(Key, "Mapped").is_none(),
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

		let Key = (Each.Path.clone(), Each.Struct.clone());

		assert!(
			Seen.insert(Key, "Pending").is_none(),
			"duplicate DTO site: {}::{}",
			Each.Path,
			Each.Struct
		);
	}

	for Each in &Manifest.Allow {
		assert!(!Each.Path.is_empty(), "allow Path is non-empty");

		assert!(!Each.Struct.is_empty(), "allow Struct is non-empty");

		assert!(!Each.Reason.is_empty(), "allow Reason is non-empty");

		let Key = (Each.Path.clone(), Each.Struct.clone());

		assert!(
			Seen.insert(Key, "Allow").is_none(),
			"duplicate DTO site: {}::{}",
			Each.Path,
			Each.Struct
		);
	}

	let Sites = MountainSites(&Root);

	assert!(!Sites.is_empty(), "Mountain source has serde derives");

	let mut SiteCounts:BTreeMap<(String, String), usize> = BTreeMap::new();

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
			"serde derive site missing from DTO.json: {}::{}",
			Site.0,
			Site.1
		);
	}

	for (Site, Bucket) in &Seen {
		assert!(
			SiteCounts.contains_key(Site),
			"stale DTO.json entry ({Bucket}): {}::{}",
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
