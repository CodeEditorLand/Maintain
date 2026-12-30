//! # LibraryMaintain::Test::Assembly: Element assembly declaration test
//!
//! ## Contract
//!
//! - `Compositional::Element_Assembly_Test!(Maintain, "Maintain")`: expand the
//!   tests that `MaintainDeclaration::Assembly::Graph` folds and validates, and
//!   that the declaration passes `Check` with every material carrying an
//!   address.
//! - Refuses a graph that fails to fold or a declaration with an unaddressed
//!   material (mechanism: the macro-generated test panics on failure).
//!
//! ## Limits
//!
//! - Nothing at this level: the macro supplies every test.
//!
//! Test harness: `Compositional::Element_Assembly_Test!` expands the only test.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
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

Compositional::Element_Assembly_Test!(Maintain, "Maintain");

use ::MaintainDeclaration as Maintain;
