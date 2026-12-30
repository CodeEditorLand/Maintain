//! # RunProfile: the run profiles
//!
//! ## Contract
//!
//! - `Schema index:` declares the run-profile surface: `Apply` (profile merge
//!   and validation) and `Resolve` (alias, default, environment and loader).
//! - `MUST NOT` define profile logic at this level; each child owns its own
//!   contract (mechanism: this file contains only module declarations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.
//!
//! Schema index: `Profile` declares the run-profile surface.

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

pub mod Apply;

pub mod Resolve;
