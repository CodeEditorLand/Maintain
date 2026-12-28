//! # Test::GenerationRegistry: the generation ledger covers every emitter
//!
//! ## Contract
//!
//! - `LedgerDeclaresOwnersAndGenerators`:
//!   `Element/Maintain/Model/Generation.json` parses with `Schema ==
//!   "Land.Generation/1"`, declares unique owners whose root is
//!   `Element/<Name>` and exists, and declares unique generator rows with a
//!   known owner, an existing `Source`, non-empty `Inputs`, a known `Status`
//!   and a known `Renderer`; the ledger holds 32 generators over 94 outputs (5
//!   `Registered`, 1 `Migrated`, 26 `Legacy`) and 23 artifact rows, and the
//!   seeded Maintain Codegen, Build/Mountain, Water Emit, Exchange and
//!   `Maintain.Codegen.DTO` rows are present (DTO now also owns the folded
//!   cross-language contract codecs).
//! - `DiscoveredGeneratorsAreRegisteredOnce`: the registry check passes, so
//!   every generator discovered from `Codegen::Engine::All::Operations::Const`,
//!   the `Build::Transaction::Mountain` pipeline, the Water Emit module list
//!   and the Exchange custom dialect scan appears exactly once with a matching
//!   source and producer, and no row is stale.
//! - `OutputPathsHaveOneProducer`: the collision check passes, so no output
//!   path or `path#Section` has two producers; the report-mode findings are
//!   valid.
//! - `ProvenanceHeadersMatchProducer`: the provenance check passes, so every
//!   generated `.rs`/`.ts`/`.md` output outside `Target/` carries its producer
//!   banner.
//! - `SpliceScanIsExplicitlyAllowlisted`: the splice check passes, so every
//!   current source that splices is named in the ledger's `SpliceAllow` and
//!   every other source is refused; an allowlist entry that names no registered
//!   generator source is refused.
//! - `GateWiresGenerationChecks`: `Gate::Fn` names all four generation checks.
//! - `MUST NOT` accept a missing generator, a duplicate row or a stale row
//!   (mechanism: `Gate::Generation::At::Generation_Registry_Check_At::Fn`).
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

#[path = "GenerationRegistry/Gate.rs"]
pub mod Gate;

#[path = "GenerationRegistry/Ledger.rs"]
pub mod Ledger;

#[path = "GenerationRegistry/Support.rs"]
pub mod Support;
