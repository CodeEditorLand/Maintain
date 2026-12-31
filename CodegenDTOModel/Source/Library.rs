//! # CodegenDTOModel: the shared DTO domain identity constants
//!
//! ## Contract
//!
//! - Declares `Model`, the one owner of the DTO domain id, version, producer,
//!   regen command and provenance generator.
//! - `MUST NOT` depend on Maintain or any Codegen context crate; Contract and
//!   the DTO derivation/generator read these constants.
//!
//! ## Limits
//!
//! - Pure identity constants and the Hosted provenance generator builder only.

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

pub mod Model;
