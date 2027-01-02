//! # VerificationMatrix: typed verification-matrix schema, generated coverage rows and gate inputs
//!
//! ## Contract
//!
//! - Declares `Model` (the typed verification matrix schema
//!   `Land.VerificationMatrix/1`), `Registry` (the empty authored rows, the
//!   descriptor-driven `Generated_Rows` coverage-row generator and the empty
//!   `Gaps` list) and `Gate_Inputs` (named gate input rows derived from
//!   `GeneratorRegistry` rows).
//! - `MUST` keep validation coverage procedural: Maintain's
//!   `VerificationMatrix::Rows` builds the full matrix from the empty authored
//!   rows plus one generated row per registered validator and derivation gate
//!   descriptor (typed `Kind`, owning `Source`, real test anchors and negative
//!   controls); this crate never reads Maintain's registry.
//! - `MUST` keep the three reachable from `Maintain` through the external crate
//!   path (`::VerificationMatrix::{Model, Registry, Gate_Inputs}`).
//! - `MUST NOT` depend on `Maintain`; the schema, generated rows and gate
//!   inputs are pure data with no registry, CLI or driver.
//!
//! ## Limits
//!
//! - Holds the typed matrix, generated coverage projection and gate inputs only;
//!   Maintain owns the evaluator and rendering consumers.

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

pub mod Gate_Inputs;

pub mod Model;

pub mod Registry;
