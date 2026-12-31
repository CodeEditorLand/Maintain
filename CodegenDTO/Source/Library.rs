//! # CodegenDTO: the DTO derivation and generator cluster
//!
//! ## Contract
//!
//! - Declares `Derivation` (the Maintain.Codegen.DTO derivation domain) and
//!   `Generator` (the DTO generator family).
//! - Callers reach them through `::CodegenDTO::Derivation::DTO` and
//!   `::CodegenDTO::Generator::DTO`.
//! - `MUST NOT` depend on Maintain; Contract, CodegenDTOModel and CodegenOutput
//!   are lower owners.
//!
//! ## Limits
//!
//! - Nothing at this level: crate root; each context owns its own contract.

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

pub mod Derivation;

pub mod Generator;
