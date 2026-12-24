//! # Maintain::Test::Documentation: the policy is written once and a stale tree is refused
//!
//! ## What this is
//!
//! A scratch rustdoc tree, the `_headers` writer run twice, the policy read
//! from source and from the compiled-in copy, and the verify pass run against a
//! tree stamped with the active renderer, with a different renderer, and with
//! an older policy.
//!
//! ## What it refuses
//!
//! - A second render that rewrites the read-only policy file, or a publishable
//!   tree set built by mixed renderers: the assertion fails the test.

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

#[path = "Documentation/Header.rs"]
pub mod Header;

#[path = "Documentation/Support.rs"]
pub mod Support;

#[path = "Documentation/Verify.rs"]
pub mod Verify;
