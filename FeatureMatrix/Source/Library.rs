//! # FeatureMatrix: typed feature-matrix view contract and canonical input readers
//!
//! ## Contract
//!
//! - Declares `Contract` (the feature-matrix view schema, table lists and
//!   fingerprint input paths), `Cargo` (the Mountain Cargo manifest and cfg
//!   reference reader) and `Facts` (the knowledge fact-table reader).
//! - `MUST` keep all three reachable from `Maintain` through the external crate
//!   path (`::FeatureMatrix::{Contract, Cargo, Facts}`); Maintain's
//!   `FeatureMatrix` keeps `Derive`, `Matrix` and `Validate`.
//! - `MUST NOT` depend on `Maintain`; the contract and input readers are pure
//!   data with no registry, CLI or driver.
//!
//! ## Limits
//!
//! - Holds the typed contract and input readers only; Maintain owns the view
//!   derivation, matrix rendering and validation.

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

pub mod Cargo;

pub mod Contract;

pub mod Facts;
