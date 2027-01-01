//! # LibraryMaintain::Test::Knowledge::Reconcile: a Plan and an Export that disagree
//!
//! ## Contract
//!
//! - `Reconcile::Fn(<Root>)`: reports no differences for a matching Plan and
//!   Export, and reports `Missing` and `Stale` in both directions when they
//!   disagree.
//! - `MUST` classify a failed receipt as `Failed` and `Missing`, supersede it
//!   after a later success, and reject receipts from another generation, legacy
//!   bare name, foreign projection, drifted artifact or absent artifact.
//! - `Database::KnowledgeDatabase::Replace(<Tables>, <Entries>)`: removes
//!   records the previous publication selected, leaving one operation record.
//!
//! ## Limits
//!
//! - Writes temporary fixture databases and artifacts through the real
//!   boundary; tests one projection and one operation set at a time.
//! - Does not repair discrepancies or test multiple projections in one root.
//!
//! Test harness: the test functions share the `Root`, `Plan`, `Receipt` and
//! record helper fixtures.
//!
//! Because: the comparison is only useful if it can be wrong in both
//! directions.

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

#[path = "Reconcile/Config.rs"]
pub mod Config;

#[path = "Reconcile/Match.rs"]
pub mod Match;

#[path = "Reconcile/Projection.rs"]
pub mod Projection;

#[path = "Reconcile/Refuse.rs"]
pub mod Refuse;

#[path = "Reconcile/Support.rs"]
pub mod Support;
