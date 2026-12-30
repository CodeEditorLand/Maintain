//! # RunMerge: the run-variable filter and the environment validator
//!
//! ## Contract
//!
//! - `Schema index`: declares `Filter` (the run-variable filter) and `Validate`
//!   (the environment validator).
//! - `MUST` the filter and validator read the workbench flags from the shared
//!   `RunWorkbench::Names::Const` order.
//!
//! ## Limits
//!
//! - Does not merge layers; `RunResolve` owns the four-layer merge.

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

pub mod Filter;

pub mod Validate;
