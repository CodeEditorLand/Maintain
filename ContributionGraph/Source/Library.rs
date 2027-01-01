//! # ContributionGraph: typed contribution-graph model and canonical contribution fact inputs
//!
//! ## Contract
//!
//! - Declares `Model` (typed contribution-graph rows - nodes, edges, command
//!   and context metadata, prune candidates and graph counts) and `Facts`
//!   (reads the canonical Rest contribution fact and store-backed contribution
//!   rows, returning the typed input facts plus SHA-256 input digests).
//! - `MUST` keep both reachable from `Maintain` through the external crate path
//!   (`::ContributionGraph::{Model, Facts}`); Maintain's `ContributionGraph`
//!   keeps the graph computation, liveness, DCE, domain adapters, gate, render
//!   and tests.
//! - `MUST NOT` depend on `Maintain`; the model and inputs are pure data with
//!   no registry, CLI or driver.
//!
//! ## Limits
//!
//! - Holds the typed model and input readers only; Maintain owns the graph
//!   computation, derivation domain adapter, certificate rendering and gate.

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

pub mod Facts;

pub mod Model;
