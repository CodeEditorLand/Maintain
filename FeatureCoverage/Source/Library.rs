//! # FeatureCoverage: typed feature taxonomy and coverage cell contract
//!
//! ## Contract
//!
//! - Declares `Contract` (the feature-coverage view schema tag, domain id,
//!   version, artifact directory, fingerprint inputs and path join) and `Model`
//!   (the closed `CoverageClass`, the feature taxonomy row, the per-profile
//!   coverage cell, the variant group row, invariants, gaps, counts, the
//!   derived view and the `Store::Derived` row projection).
//! - `MUST` keep the typed contract and rows reachable from `Maintain` through
//!   the external crate path (`::FeatureCoverage::{Contract, Model}`);
//!   Maintain's `FeatureCoverage` keeps `Derive`, `Render` and `Validate`.
//! - `MUST NOT` depend on `Maintain`; the contract and rows are pure data with
//!   no registry, CLI or driver.
//!
//! ## Limits
//!
//! - Holds the typed contract and rows only; Maintain owns the derivation,
//!   validation, certificate and publication.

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

pub mod Contract;

pub mod Model;
