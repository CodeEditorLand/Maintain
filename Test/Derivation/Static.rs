//! # Test::Derivation::Static: every Maintain derivation domain is catalogued
//!
//! ## Contract
//!
//! - `Every_Maintain_Domain_Is_Registered`: the typed catalog and behavior
//!   owners agree: every catalog row has a unique behavior adapter, every
//!   behavior names a catalog row with non-empty implemented domain id and
//!   version, every registry derivation row names a catalog row, and every
//!   derivation ledger source resolves to a file in the derived
//!   `SourceInventory` snapshot (`SourceInventory::Query::Require_Files`).
//! - `Catalog_Is_Structurally_Valid`: `Catalog::Validate()` reports no findings
//!   and every row has a non-empty id, version and description.
//! - `MUST` fail when a catalog row lacks a typed behavior, a behavior names
//!   no catalog row, or a derivation ledger source is absent from the derived
//!   source inventory.
//!
//! ## Limits
//!
//! - Typed registry and inventory facts only; no source scanner, regex or
//!   macro-expanded compilation. A domain declared outside the registry is not
//!   discovered by this check.
//!
//! Because: an unregistered or behavior-less domain is an orphan derivation;
//! the typed catalog and source inventory are the owners of both truths.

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

use bbtree::unsync::BBTreeSet;

use LibraryMaintain::Derivation::{Catalog, SourceInventory::Query as Source_Query};

#[test]
fn Every_Maintain_Domain_Is_Registered() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	let Snapshot = Source_Query::Snapshot(&Root).expect("source inventory snapshot");

	let Entries = Catalog::All();

	assert!(!Entries.is_empty(), "catalog is empty");

	let Catalog_IDs: BBTreeSet<&str> =
		Entries.iter().map(|Each| Each.ID).collect();

	assert_eq!(Catalog_IDs.len(), Entries.len(), "catalog domain IDs must be unique");

	let Behaviors = Catalog::Behavior_Domain_IDs();

	let Behavior_IDs: BBTreeSet<&str> =
		Behaviors.iter().map(|(ID, _, _)| *ID).collect();

	assert_eq!(Behavior_IDs.len(), Behaviors.len(), "catalog behavior IDs must be unique");

	for Entry in &Entries {
		assert!(
			Behavior_IDs.contains(Entry.ID),
			"catalog domain {} has no typed behavior adapter",
			Entry.ID
		);
	}

	for (ID, Domain_ID, Version) in &Behaviors {
		assert!(Catalog_IDs.contains(ID), "behavior {} has no catalog row", ID);

		assert!(!Domain_ID.is_empty(), "behavior {ID} implements an empty domain id");

		assert!(!Version.is_empty(), "behavior {ID} implements an empty domain version");
	}

	let Rows = ::GeneratorRegistry::Derivation::Derivations::Fn();

	let Sources: Vec<&str> = Rows.iter().map(|Each| Each.Ledger.Source).collect();

	Source_Query::Require_Files(&Snapshot, &Sources)
		.unwrap_or_else(|Why| panic!("{Why}"));

	for Row in Rows {
		assert!(
			Catalog_IDs.contains(Row.ID),
			"derivation {} is missing from Catalog::All",
			Row.ID
		);
	}
}

#[test]
fn Catalog_Is_Structurally_Valid() {
	let Entries = Catalog::All();

	assert!(!Entries.is_empty(), "catalog is empty");

	let Findings = Catalog::Validate();

	assert!(Findings.is_empty(), "catalog findings: {Findings:?}");

	for Entry in &Entries {
		assert!(!Entry.ID.is_empty(), "catalog row with empty id");

		assert!(
			!Entry.Version.is_empty(),
			"catalog row {} has an empty version",
			Entry.ID
		);

		assert!(
			!Entry.Description.is_empty(),
			"catalog row {} has an empty description",
			Entry.ID
		);
	}
}
