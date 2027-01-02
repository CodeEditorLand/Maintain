//! # VerificationMatrix: typed verification-matrix schema, authored rows, projection and rendering
//!
//! ## Contract
//!
//! - Declares `Model` (the typed verification matrix schema
//!   `Land.VerificationMatrix/1`), `Registry` (the authored invariant rows and
//!   the descriptor-driven `Generated_Rows` coverage-row generator), `Evaluate`
//!   (the pure projection of rows into the matrix, coverage counts and
//!   findings) and `Render` (deterministic Markdown and JSON projections).
//! - `MUST` keep validation coverage procedural: Maintain's
//!   `VerificationMatrix::Rows` builds the full matrix from the authored rows
//!   plus one generated row per registered validator and derivation gate
//!   descriptor (typed `Kind`, owning `Source`, real test anchors and negative
//!   controls); this crate never reads Maintain's registry.
//! - `MUST` keep all four reachable from `Maintain` through the external crate
//!   path (`::VerificationMatrix::{Model, Registry, Evaluate, Render}`);
//!   Maintain's `VerificationMatrix` keeps the tree-checking `Gate` and
//!   `Tests`.
//! - `MUST NOT` depend on `Maintain`; the schema, authored rows, evaluation and
//!   rendering are pure data with no registry, CLI or driver.
//!
//! ## Limits
//!
//! - Holds the typed matrix and pure projection only; Maintain owns the gate
//!   that checks tree anchors and validator/gate registration.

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

pub mod Evaluate;

pub mod Gate_Inputs;

pub mod Model;

pub mod Registry;

pub mod Render;
