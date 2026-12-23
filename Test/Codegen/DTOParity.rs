//! # LibraryMaintain::Test::Codegen::DTOParity: the DTO parity gate
//!
//! ## Contract
//!
//! - `GateWiresDTOParity`: `Gate::Fn` names `DTOParity`.
//! - `ParityPasses`: `Gate::DTO_Parity` accepts the committed classification,
//!   the Mapped targets and the generated outputs.
//! - `ClassificationCounts`: the classification has Mapped 22 / Pending 61 /
//!   Allow 26 = 109 rows, every row has its required owner/missing/reason
//!   fields, and every Mountain serde derive site is covered exactly once.
//! - `MappedTargetsResolve`: every Mapped target resolves to a declared Common
//!   DTO item of the same kind and a valid mode.
//! - `MUST` fail on an uncovered site, an unresolved target or a stale output
//!   (mechanism: `Gate::DTO_Parity`).
//!
//! ## Limits
//!
//! - Reads the committed tree; it does not mutate the manifests or outputs.
//! - The field-parity rule is the gate's: wire names for `Alias`, Rust field
//!   names for `Adapt`.
//!
//! Because: the classification manifest is the DTO migration ledger, and the
//! gate joins it to the Common DTO source and the generated outputs.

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

use std::{collections::BTreeSet, path::PathBuf};

use LibraryMaintain::{Derive, Gate};

/// The repository root, two levels above `Element/Maintain`.
fn RepoRoot() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `Gate::Fn` wires the DTO parity check.
#[test]
fn GateWiresDTOParity() {
	let Text = std::fs::read_to_string(
		RepoRoot().join("Element/Maintain/Configuration/Source/Gate.rs"),
	)
	.expect("Gate.rs");

	assert!(Text.contains("\"DTOParity\""), "DTOParity is not wired");
}

/// The DTO parity gate accepts the committed tree.
#[test]
fn ParityPasses() { Gate::DTO_Parity().expect("DTO parity gate passes"); }

/// The classification counts and serde-site coverage are exact.
#[test]
fn ClassificationCounts() {
	let Root = RepoRoot();

	let Manifest =
		Derive::DTO::Read_Classification(&Root).expect("classification");

	assert_eq!(Manifest.Mapped.len(), 22, "Mapped rows");

	assert_eq!(Manifest.Pending.len(), 61, "Pending rows");

	assert_eq!(Manifest.Allow.len(), 26, "Allow rows");

	let Sites = Derive::DTO::Mountain_Sites(&Root);

	assert_eq!(Sites.len(), 109, "Mountain serde derive sites");

	let mut Seen:BTreeSet<(String, String)> = BTreeSet::new();

	for Row in &Manifest.Mapped {
		assert!(!Row.Path.is_empty() && !Row.Struct.is_empty());
		assert!(!Row.Common.is_empty() && !Row.Mode.is_empty());
		assert!(Root.join(&Row.Path).is_file());

		assert!(
			Seen.insert((Row.Path.clone(), Row.Struct.clone())),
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
			Seen.insert((Row.Path.clone(), Row.Struct.clone())),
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
			Seen.insert((Row.Path.clone(), Row.Struct.clone())),
			"duplicate allow site: {}::{}",
			Row.Path,
			Row.Struct
		);
	}

	let Site_Set:BTreeSet<(String, String)> = Sites.into_iter().collect();

	assert_eq!(Seen, Site_Set, "classification equals the serde sites");
}

/// Every Mapped target resolves to a declared Common item of the same kind.
#[test]
fn MappedTargetsResolve() {
	let Root = RepoRoot();

	let Project = Derive::DTO::Fn(&Root).expect("derived DTO project");

	for Row in &Project.Classification.Mapped {
		let Target = Derive::DTO::Common_Target(&Project, &Row.Common)
			.unwrap_or_else(|Why| panic!("{}: {Why}", Row.Common));

		let Mountain =
			Derive::DTO::Mountain_Item(&Root, &Row.Path, &Row.Struct)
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
