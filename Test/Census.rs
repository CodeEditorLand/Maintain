//! # LibraryMaintain::Test::Census: census counts over a fixture tree
//!
//! ## Contract
//!
//! - `Census_Counts_Rust_Files_And_Tokens`: assert `Census::Fn::Fn` counts two Rust
//!   files, three lines and one of each panic-prone token while ignoring
//!   `Target` and non-Rust files.
//! - `Census_Groups_By_Crate`: assert `Census::By_Crate::Fn` reports one row for
//!   the single fixture crate with its file and line counts.
//! - `Census_Groups_Substrate_Crates`: assert `Census::By_Crate::Fn` also reports
//!   crates below `Substrate/*` beside the Element crates.
//! - `Census_Refuses_A_Missing_Root`: assert `Census::Fn::Fn` returns `Err` for a
//!   root that does not exist.
//! - Refuses a wrong count or a missing-root `Ok` (mechanism: `assert_eq!` and
//!   `assert!`).
//!
//! ## Limits
//!
//! - Builds a temporary fixture under the system temp directory and removes it
//!   after each test; it does not measure the real tree.
//!
//! Test harness: `Temp_Tree` is the shared fixture builder for the three
//! tests.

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

#[path = "Census/Census.rs"]
pub mod Census;

#[path = "Census/Support.rs"]
pub mod Support;
