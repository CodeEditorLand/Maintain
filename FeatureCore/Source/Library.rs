//! # FeatureCore: the canonical feature and capability registry leaf of Maintain
//!
//! ## Contract
//!
//! - Declares `Model` (the typed feature, capability, snapshot and conformance
//!   rows) and `Registry` (the one canonical feature and capability registry
//!   with its pure lookups).
//! - `MUST` keep both reachable from `Maintain` and `Codegen` through the
//!   external crate path (`::FeatureCore::{Model, Registry}`); Maintain's
//!   `FeatureCore` keeps the domain adapters (`Derive`, `Resolve`, `Graph`,
//!   `Render`, `Validate`, `Contract`, `Tests`).
//! - `MUST NOT` depend on `Maintain`; the rows are pure data with no registry,
//!   CLI or driver.
//!
//! ## Limits
//!
//! - Holds declarations and the typed model only; Maintain owns profile
//!   resolution, validation, rendering and generation.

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

pub mod Model;

pub mod Registry;

pub mod Service;

#[cfg(test)]
mod Tests;
