//! # Test::GenerationRegistry: the generation ledger covers every emitter
//!
//! ## Contract
//!
//! - `LedgerDeclaresOwnersAndGenerators`:
//!   `Element/Maintain/Model/Generation.json` parses with `Schema ==
//!   "Land.Generation/1"`, declares unique owners whose root is
//!   `Element/<Name>` and exists, and declares unique generator rows with a
//!   known owner, an existing `Source`, non-empty `Inputs`, a known `Status`
//!   and a known `Renderer`; the ledger holds 31 generators over 87 outputs (4
//!   `Registered`, 1 `Migrated`, 26 `Legacy`), and the seeded Maintain Codegen,
//!   Build/Mountain, Water Emit, Exchange and `Maintain.Codegen.DTO` rows are
//!   present.
//! - `DiscoveredGeneratorsAreRegisteredOnce`: the registry check passes, so
//!   every generator discovered from `Codegen::All::Operations`, the
//!   `Build::Mountain` pipeline, the Water Emit module list and the Exchange
//!   custom dialect scan appears exactly once with a matching source and
//!   producer, and no row is stale.
//! - `OutputPathsHaveOneProducer`: the collision check passes, so no output
//!   path or `path#Section` has two producers; the report-mode findings are
//!   valid.
//! - `ProvenanceHeadersMatchProducer`: the provenance check passes, so every
//!   generated `.rs`/`.ts`/`.md` output outside `Target/` carries its producer
//!   banner.
//! - `SpliceScanIsExplicitlyAllowlisted`: the splice check passes, so every
//!   current source that splices is named in the ledger's `SpliceAllow` and
//!   every other source is refused; an allowlist entry that names no
//!   registered generator source is refused.
//! - `GateWiresGenerationChecks`: `Gate::Fn` names all four generation checks.
//! - `MUST NOT` accept a missing generator, a duplicate row or a stale row
//!   (mechanism: `Gate::Generation_Registry_Check_At`).
//!
//! ## Limits
//!
//! - The gate checks are report/allowlist mode: current legacy sources are
//!   tolerated for splicing and current tree overlaps are recorded as findings.
//! - The discovery check reads the pipeline and module-list sources as text; it
//!   does not evaluate the build scripts.
//!
//! Because: the generation registry is the migration ledger, and a generator
//! that escaped it would silently bypass the provenance and collision gates.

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
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::Gate;

/// The repository root, two levels above `Element/Maintain`.
fn RepoRoot() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Read and parse the generation ledger below `Root`.
fn Ledger(Root:&Path) -> Gate::Generation_Ledger {
	let At = Root.join("Element/Maintain/Model/Generation.json");

	let Text = std::fs::read_to_string(&At)
		.unwrap_or_else(|Cause| panic!("{}: {Cause}", At.display()));

	serde_json::from_str(&Text)
		.unwrap_or_else(|Cause| panic!("{}: {Cause}", At.display()))
}

/// The ledger declares unique owners and unique generator rows with real
/// sources and known statuses and renderers.
#[test]
fn LedgerDeclaresOwnersAndGenerators() {
	let Root = RepoRoot();

	let Ledger = Ledger(&Root);

	assert_eq!(Ledger.Schema, "Land.Generation/1");

	assert!(!Ledger.Owners.is_empty(), "ledger declares owners");

	let mut Owners:BTreeSet<String> = BTreeSet::new();

	for Owner in &Ledger.Owners {
		assert!(!Owner.Name.is_empty(), "owner Name is non-empty");

		assert!(
			Owners.insert(Owner.Name.clone()),
			"duplicate owner: {}",
			Owner.Name
		);

		assert_eq!(
			Owner.Root,
			format!("Element/{}", Owner.Name),
			"owner root matches Element/<Name>"
		);

		assert!(
			Root.join(&Owner.Root).is_dir(),
			"owner root missing: {}",
			Owner.Root
		);

		assert!(
			!Owner.Provides.is_empty(),
			"{} provides a capability",
			Owner.Name
		);
	}

	assert!(!Ledger.Generators.is_empty(), "ledger declares generators");

	assert_eq!(Ledger.Generators.len(), 31, "ledger declares 31 generators");

	let Outputs:usize =
		Ledger.Generators.iter().map(|Each| Each.Outputs.len()).sum();

	assert_eq!(Outputs, 87, "ledger declares 87 outputs");

	let Registered:usize = Ledger
		.Generators
		.iter()
		.filter(|Each| Each.Status == "Registered")
		.count();

	assert_eq!(Registered, 4, "4 Registered generators");

	let Migrated:usize = Ledger
		.Generators
		.iter()
		.filter(|Each| Each.Status == "Migrated")
		.count();

	assert_eq!(Migrated, 1, "1 Migrated generator");

	let Legacy:usize =
		Ledger.Generators.iter().filter(|Each| Each.Status == "Legacy").count();

	assert_eq!(Legacy, 26, "26 Legacy generators");

	let mut IDs:BTreeSet<String> = BTreeSet::new();

	for Row in &Ledger.Generators {
		assert!(!Row.ID.is_empty(), "generator ID is non-empty");

		assert!(IDs.insert(Row.ID.clone()), "duplicate generator: {}", Row.ID);

		assert!(
			Owners.contains(&Row.Owner),
			"{} names unknown owner {}",
			Row.ID,
			Row.Owner
		);

		assert!(
			Root.join(&Row.Source).is_file(),
			"{} source missing: {}",
			Row.ID,
			Row.Source
		);

		assert!(!Row.Inputs.is_empty(), "{} declares inputs", Row.ID);

		assert!(
			matches!(
				Row.Status.as_str(),
				"Registered" | "Migrated" | "Legacy" | "Retired"
			),
			"{} has unknown status {}",
			Row.ID,
			Row.Status
		);

		assert!(
			matches!(
				Row.Renderer.as_str(),
				"tsrs" | "Template" | "Quote" | "Serde" | "Json" | "Raw"
			),
			"{} has unknown renderer {}",
			Row.ID,
			Row.Renderer
		);
	}

	for ID in [
		"Maintain.Codegen.Reverse",
		"Maintain.Codegen.Services",
		"Maintain.Codegen.Sync",
		"Maintain.Codegen.Contract",
		"Maintain.Codegen.Product",
		"Maintain.Codegen.Identity",
		"Maintain.Codegen.Tier",
		"Maintain.Codegen.SwallowRules",
		"Maintain.Codegen.Transport",
		"Maintain.Codegen.DTO",
		"Maintain.Build.Mountain.EffectClaims",
		"Maintain.Build.Mountain.TrackModel",
		"Maintain.Build.Mountain.Agent",
		"Maintain.Build.Mountain.Constants",
		"Maintain.Build.Mountain.Lifecycle",
		"Maintain.Build.Mountain.TauriConfig",
		"Maintain.Build.Mountain.EditorModel",
		"Maintain.Derive.Implementation",
		"Water.Emit.Emit",
		"Water.Emit.Cocoon",
		"Water.Emit.Vine",
		"Water.Emit.SurfaceTree",
		"Water.Emit.Summary",
		"Exchange.Catalog",
		"Exchange.Generation",
	] {
		assert!(IDs.contains(ID), "ledger is missing generator {ID}");
	}

	assert!(
		Ledger.Findings.iter().all(|Each| Each.Mode == "Report"),
		"findings are report-mode"
	);

	assert!(!Ledger.Findings.is_empty(), "tree overlaps are recorded");
}

/// Every discovered generator appears once with a matching source and producer.
#[test]
fn DiscoveredGeneratorsAreRegisteredOnce() {
	Gate::Generation_Registry_Check_At(&RepoRoot())
		.expect("every discovered generator has exactly one registry row");
}

/// No output path or section has two producers.
#[test]
fn OutputPathsHaveOneProducer() {
	Gate::Generation_Collision_Check_At(&RepoRoot())
		.expect("every generated output has one producer");
}

/// Generated code and markdown carry the producer banner.
#[test]
fn ProvenanceHeadersMatchProducer() {
	Gate::Generation_Provenance_Check_At(&RepoRoot())
		.expect("every generated output carries its producer banner");
}

/// The splice scan is explicitly allowlisted per source.
#[test]
fn SpliceScanIsExplicitlyAllowlisted() {
	Gate::Generation_Splice_Check_At(&RepoRoot())
		.expect("splice scan passes with the explicit allowlist");
}

/// `Gate::Fn` wires all four generation checks.
#[test]
fn GateWiresGenerationChecks() {
	let Root = RepoRoot();

	let At = Root.join("Element/Maintain/Configuration/Source/Gate.rs");

	let Text = std::fs::read_to_string(&At)
		.unwrap_or_else(|Cause| panic!("{}: {Cause}", At.display()));

	for Name in [
		"GenerationRegistryCheck",
		"GenerationCollisionCheck",
		"GenerationSpliceCheck",
		"GenerationProvenanceCheck",
	] {
		assert!(
			Text.contains(&format!("\"{Name}\"")),
			"gate {Name} is not wired into Gate::Fn"
		);
	}
}
