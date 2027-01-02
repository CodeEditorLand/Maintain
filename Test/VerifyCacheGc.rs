//! # VerifyCacheGc: generic verification-ledger GC, invalidation and report-object retention
//!
//! ## Contract
//!
//! - `Validate::Incremental::Prune` heals corrupt markers and report rows whose
//!   report object is missing/corrupt, prunes slots outside `Keep`, bounds each
//!   scanned namespace oldest-first and leaves valid stage markers of other
//!   output classes (for example `gate:<Name>#Outcome` sections) with their
//!   stage owner; it emits one `Maintain.Verify.CachePrune` record and reports
//!   scanned/kept/pruned/corrupt/failed entries, reclaimed bytes, per-namespace
//!   rows and consumed cross-owner invalidations.
//! - `Invalidate` evicts one pass/report slot without touching a section
//!   marker, healing undecodable, foreign-schema, empty-output and
//!   Output_Digest- mismatched slot entries; `Invalidate_Generator` does the
//!   same plus evicts one slot recorded under a stale generator or invalid
//!   identity (corrupt shapes are healed regardless of the requested
//!   generator), `Invalidate_Stage` evicts one verification namespace (every
//!   namespace when empty), and `Cross_Owner_Changed` /
//!   `Invalidate_Cross_Owner` invalidate all verification rows only for
//!   Registry/Ownership/WorkspaceTopology/Template/
//!   Configuration/Cargo/.config/land inputs and return zero for unrelated
//!   source changes.
//! - `Hosted::Stage::Cache::Collect_With_Dead` evicts owner-supplied dead rows
//!   through the shared collection policy, and `Collect` retains a verification
//!   report object referenced by a surviving report marker (virtual output
//!   row).
//! - `Prune` never records a pass outcome and respects the full/release bypass
//!   scope; a failed `Record` inside `Bypass_Scope` leaves the ledger
//!   unchanged. `Record_Report` refuses reports with `Error` rows (pass-only
//!   recording) and records passing validator report rows that
//!   `Probe_Report`/`Outcomes` see.
//! - Pool workers inherit an outer full/release bypass through
//!   `Bypass_Scope::Inherit`, so certificate/validator/documentation `Probe`
//!   calls miss and `Record` calls no-op inside the bypass scope.
//! - A marker's recorded `Stage` is part of ledger classification: pass, report
//!   and Scenario cache probes reject a marker whose Stage differs from the
//!   requested stage, so a stage-tampered row cannot be replayed while
//!   Outcomes/Prune classify it under another stage.
//! - `Prune_Namespace_Row.Failed` matches intended victims still present after
//!   collection (leased rows), `Test::Cache::Prune_Maintenance` prunes retired
//!   manifest scenarios while keeping active ones, and
//!   `Validate::Certificate::Active_Paths` keeps active certificate rows while
//!   retired certificate paths are pruned.
//! - Real `Scenario::Cache` two-output pass+report rows are shared ledger
//!   `Outcome_Row`s, retained through `Collect`, pruned when their manifest
//!   definition is removed, healed when their report object is missing or its
//!   payload undecodable, non-pass, failed-summary or names a foreign scenario
//!   (`Scenario::Cache::Decode_Current` requires the report scenario reference
//!   to match `scenario:<ID>`), and healed again by a fresh scenario run;
//!   malformed scenario-slot shapes are corrupt in prune/invalidate; every
//!   declared verification namespace is a valid Hosted cache namespace.
//! - Generic single-output report rows heal missing and hash-corrupt objects
//!   while valid report objects stay; held leases on report rows or corrupt
//!   rows report accurate per-namespace Failed counts and retry after release.
//! - A leased two-output scenario row retains its report object with Failed=1
//!   until release, then prunes and sweeps the object; `Invalidate*` hooks
//!   respect leases, return removed counts and add to pending invalidation only
//!   for actually removed rows.
//! - `MUST` use temporary directories only, serialize environment mutation
//!   through `TestSupport::Serial`, and isolate the cache environment through
//!   `TestSupport::Environment::Cache`.
//!
//! ## Limits
//!
//! - Exercises the ledger manager and GC seams directly; it does not run the
//!   full Validate/Gate/Regenerate/Provenance stage bodies.
//!
//! Test harness: `Support` (`Has_Gate_Section`, `Identity`, `Names`, `Pass`,
//! `Temp`) holds the shared helpers; each leaf imports them in its footer.
//!
//! The target is a router: `Bypass`, `Gate`, `Invalidate`, `Marker`, `Prune`,
//! `Report`, `Scenario` and `Support` declare one module per leaf.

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

#[path = "VerifyCacheGc/Bypass.rs"]
pub mod Bypass;

#[path = "VerifyCacheGc/Gate.rs"]
pub mod Gate;

#[path = "VerifyCacheGc/Invalidate.rs"]
pub mod Invalidate;

#[path = "VerifyCacheGc/Marker.rs"]
pub mod Marker;

#[path = "VerifyCacheGc/Prune.rs"]
pub mod Prune;

#[path = "VerifyCacheGc/Report.rs"]
pub mod Report;

#[path = "VerifyCacheGc/Scenario.rs"]
pub mod Scenario;

#[path = "VerifyCacheGc/Support.rs"]
pub mod Support;
