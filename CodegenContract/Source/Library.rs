//! # CodegenContract: the cross-language contract codec, DTO derivation and DTO generator cluster
//!
//! ## Contract
//!
//! - Declares the self-contained Codegen contexts Contract, Derivation, Generator as modules;
//!   callers reach them through the external crate path `::CodegenContract::<Context>`.
//! - `MUST NOT` depend on Maintain; this crate sits below Maintain.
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

pub mod Contract;

pub mod Derivation;

pub mod Generator;
