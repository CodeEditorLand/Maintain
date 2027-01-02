//! # CodegenTypeScriptMirror: the typed TypeScript interface-mirror generator family
//!
//! ## Contract
//!
//! - Declares the self-contained Codegen generator family TypeScriptMirror;
//!   callers reach it through the external crate path
//!   `::CodegenTypeScriptMirror::TypeScriptMirror::*`.
//! - `MUST NOT` depend on Maintain; this crate sits below Maintain.
//!
//! ## Limits
//!
//! - Nothing at this level: crate root; the generator owns its own contract.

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

pub mod TypeScriptMirror;
