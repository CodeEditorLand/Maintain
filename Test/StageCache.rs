//! # StageCache: Maintain cold/warm stage-cache wiring matrix on scratch roots
//!
//! ## Contract
//!
//! - Each wired Maintain stage is exercised on a temporary Land root: the first
//!   write run is `Miss`/`Cold` and writes its declared outputs, the second run
//!   is `Hit`/`Current` and does not rewrite them, and the recorded marker
//!   carries the stage generator identity and output rows.
//! - `Codegen::Engine::Run::Fn` (the `DirectoryFence` generator): an input
//!   change misses with `Input_Changed`; a `DryRun` configuration change misses
//!   with `Configuration_Changed`; deleting an output and its object misses
//!   with `Output_Missing`; altering an output byte and removing its object
//!   misses with `Output_Changed`; deleting only the file restores it through
//!   `Probe_Restore` as a hit; `LAND_REACTOR_BUILD=0` reports
//!   `Uncached`/`Cache_Disabled` and writes no marker.
//! - `Codegen::Engine::Run::Fn` per-file and stale matrix: tampering one output
//!   and dropping its object rewrites only that output while sibling mtimes
//!   stay unchanged; deleting one output and its object restores only that
//!   output; a previous marker with an extra plain-file output deletes the
//!   stale file on a real run (`Changed=true`, new marker records only declared
//!   outputs), while a dry run reports it without deleting or recording.
//! - `Codegen::Engine::All::Plan::Waves`: the wave plan is deterministic,
//!   covers every `Operations::Const` entry once, and keeps conflicting verbs
//!   in separate waves.
//! - `Codegen::Engine::Run::Fn` per-verb batch matrix (`Endpoint` stamped and
//!   `DiagnosticRegistry` verbatim): cold misses write every output, warm hits
//!   rewrite nothing, tampering one output and dropping its object rewrites
//!   only that output while sibling mtimes stay unchanged, and deleting one
//!   output and its object restores only that output.
//! - `Codegen::Engine::Run::Fn` single-output matrix (`PathLayout` and
//!   `EnvironmentDescriptor`, both on shared `Emit::Skip::Verbatim`): cold
//!   writes, warm hits without rewriting, tampering plus object removal misses
//!   `Output_Changed`, and deleting plus object removal misses
//!   `Output_Missing`; both restore the original bytes.
//! - `Codegen::Engine::Run::Fn` remaining batch verbs: `TerminalRegistry`
//!   (`Output::Batch::Bytes`) and `EnvironmentRegistry`
//!   (`Output::Batch::Verbatim` with directory `Output::Prune`)
//!   cold/warm/tamper/delete with sibling-mtime checks; the EnvironmentRegistry
//!   miss prunes a stale file under its generated directory while restoring the
//!   changed sibling.
//! - `Codegen::Engine::Run::Fn` `Tier` (`Output::Batch::Bytes_Emits`, single
//!   Wind mirror) and `URISchemeRegistry` (`Output::Batch::Bytes`, three
//!   outputs): cold/warm/tamper/delete with sibling-mtime checks on the batch
//!   verb; both restore original bytes.
//! - `Derivation::Catalog` `Emit_One`/`Check_One` on the registered
//!   zero-artifact `tools.build-config` domain: the cold emit is `Miss`/`Cold`
//!   and records the verified `derivation:tools.build-config#Output` identity
//!   row, the warm emit and check are `Hit`/`Current`, a changed declared input
//!   is `Miss`/`Input_Changed`, the recorded marker identity explains
//!   `Generator_Changed`, `Configuration_Changed` and `Input_Changed`, and a
//!   disabled cache reports `Uncached`/`Cache_Disabled` for both emit and check
//!   and writes no marker. The artifact-bearing scratch-domain
//!   `Emit_Domain`/`Check_Domain` matrix lives in the owning module's unit
//!   tests (`Configuration/Source/Derivation/Catalog.rs`).
//! - `Registry::Projection::Publish`: cold publish returns `Ok(true)` and
//!   publishes the `DerivedGenerationRegistry` rows, the second run returns
//!   `Ok(false)` as `Hit`/`Current`; removing the store misses with
//!   `Output_Missing`; replacing the section rows misses with `Output_Changed`;
//!   a disabled cache reports `Uncached`/`Cache_Disabled` and writes no marker.
//! - `StateAuthority::Derived::Publish::Fn`: a recorded identity marker hits with `Ok(0)`
//!   and leaves the published `DerivedStateAuthority` section untouched; the
//!   same marker identity explains `Input_Changed`, `Generator_Changed`,
//!   `Configuration_Changed`, `Output_Missing` and `Output_Changed`; the
//!   cache-disabled probe is `Uncached`/`Cache_Disabled` and no marker is
//!   written.
//! - `Implementation::Derive::Rows::Publish`: the recorded marker hits with
//!   `Ok(0)`, the marker identity explains `Configuration_Changed`, and a
//!   disabled cache runs the body instead of accepting the hit and never
//!   rewrites the marker.
//! - `Provenance::Run::Fn(Root, false)`: the writing run misses cold with
//!   `Changed=true`, records the `maintain-provenance`/`write` marker with the
//!   `DerivedProvenanceLedger` and `DerivedGenerationRegistry` section rows,
//!   the second run hits with `Changed=false` and does not rewrite the store;
//!   the marker identity explains `Generator_Changed`, `Configuration_Changed`
//!   and `Input_Changed`; editing a declared ledger input misses with
//!   `Input_Changed`; removing the store misses with `Output_Missing`; a
//!   disabled cache reports `Uncached`/`Cache_Disabled` and writes no marker.
//!   `--Check` stays always-run and consults no stage marker.
//! - `Gate::Stage::Run`: the outcome codec round-trips length fields, tabs and
//!   newlines; a cold run misses with `Cold`, records the `gate:<Name>#Outcome`
//!   outcome section and its content-addressed object; the warm run hits
//!   without running the body; input and configuration changes miss with
//!   `Input_Changed` and `Configuration_Changed`; removing the outcome object
//!   misses with `Output_Missing`; failed outcomes are never recorded; a
//!   disabled cache reports `Uncached`/`Cache_Disabled` and writes no marker.
//! - `Manual::Run::Fn`: the writing run misses cold and writes the manual tree,
//!   the second run hits and rewrites nothing; `Check`/`DryRun` always render
//!   without consulting or writing the cache; removing the manual tree misses
//!   with `Output_Missing`; editing a generated page misses with
//!   `Output_Changed`; editing a catalog input misses with `Input_Changed`; a
//!   disabled cache reports `Uncached`/`Cache_Disabled` and writes no marker.
//! - `Manual::Run::Fn` per-page incremental: cold writes every page and records
//!   one `maintain-manual`/`page/<At>` marker per output; a pairings input
//!   change rewrites only the changed profile and index pages while unrelated
//!   pages keep their bytes and mtimes; a template edit invalidates its page
//!   and the whole-tree input; deleting a page with the whole-tree marker
//!   evicted repairs only that page through its per-page slot; the incremental
//!   tree digest equals a fresh cold tree.
//! - `Template::Profiles::Project::Fn`: cold writes every profile config,
//!   pairing manifest, alias table and descriptor table with per-output
//!   `maintain-template` markers; a warm run is unchanged; a pairings input
//!   change rewrites only the affected profile and aggregate files; a deleted
//!   profile file is restored; a disabled cache writes no marker; the
//!   incremental generated tree equals a fresh cold tree.
//! - `Template::NPMrc::Write::Fn`, `Template::CargoConfig::Project::Write::Fn`
//!   and `Template::TsconfigCheck::Write::Fn`: cold write, warm hit, deleted
//!   output repair and tsconfig tamper repair through their output slots.
//! - `MUST` use temporary directories only, serialize every test and every
//!   environment mutation through one guard, and restore every variable.
//!
//! ## Limits
//!
//! - `StateAuthority::Derived::Publish::Fn` cannot derive its full matrix on a synthetic
//!   root; the hit path proves the body is skipped, and the cold probe is
//!   asserted directly on the stage identity.
//! - The `Manual` scratch root copies the authored catalog inputs from this
//!   checkout and never touches the repository tree or its stage cache.

//!
//! Test harness: the crate-root target is a thin router; `Codegen`, `Derivation`, `Gate`, `Implementation`, `Manual`, `Provenance`, `Registry`, `StateAuthority`, `Support` and `Template` declare one module per test or helper leaf. Every leaf is self-contained and imports its own footer dependencies.
//!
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

#[path = "StageCache/Codegen.rs"]
pub mod Codegen;

#[path = "StageCache/Derivation.rs"]
pub mod Derivation;

#[path = "StageCache/Gate.rs"]
pub mod Gate;

#[path = "StageCache/Implementation.rs"]
pub mod Implementation;

#[path = "StageCache/Manual.rs"]
pub mod Manual;

#[path = "StageCache/Provenance.rs"]
pub mod Provenance;

#[path = "StageCache/Registry.rs"]
pub mod Registry;

#[path = "StageCache/StateAuthority.rs"]
pub mod StateAuthority;

#[path = "StageCache/Support.rs"]
pub mod Support;

#[path = "StageCache/Template.rs"]
pub mod Template;
