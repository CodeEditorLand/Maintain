//! # RunFallback: the values a run falls back to
//!
//! ## Contract
//!
//! - `Const`: `"."`, the working directory a run falls back to.
//! - `MUST NOT` derive any name from a file name; each child exports its
//!   literal as `Const`.
//! - `MUST` keep every fallback and variable name as its shipped literal.
//!
//! ## Limits
//!
//! - Does not resolve `Const` against the current directory; it is the literal
//!   fallback only.
//! - Each child module owns its own value.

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

/// The working directory a run falls back to.
pub const Const: &str = ".";

pub mod Flavour;

pub mod Path;

pub mod Port;

pub mod Switch;
