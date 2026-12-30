//! # Fixture: the store fixture and the environment it lives in
//!
//! ## Contract
//!
//! - Declares `Environment`: the checks that prove the store fixture's
//!   environment - determinism, provenance, source digests, poison detection
//!   and the test-fixture exclusion.
//! - `MUST NOT` hold a fixture generator here; `Environment` reads the store
//!   the ingestion produced.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Environment` owns the checks.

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

#[macro_use]
pub mod Lexeme;

pub mod Environment;
