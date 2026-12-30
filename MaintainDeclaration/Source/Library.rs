//! # MaintainDeclaration: Maintain's declaration of how it is derived, gated, measured and applied
//!
//! ## Contract
//!
//! - Holds Maintain's Element-level declarations shared by the Maintain root:
//!   `Adapter` (the Store adapter row), `Assembly` (the Composite assembly)
//!   and `Uses` (the sealed tool doors).
//! - `MUST NOT` depend on `Maintain`; consumers reach the declarations through
//!   the external crate path `::MaintainDeclaration::<Module>`.
//!
//! ## Limits
//!
//! - Declaration data and macros only; Maintain's `Configuration`, `CLI`,
//!   `Gate` and `Test` keep the behaviour that consumes them.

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

pub mod Adapter;

pub mod Assembly;

pub mod Uses;
