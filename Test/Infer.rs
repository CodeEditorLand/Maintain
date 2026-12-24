//! # LibraryMaintain::Test::Infer: tests for `Build::Driver::Infer`
//!
//! ## Contract
//!
//! - `Infer::Run(<Plan>, <Context>)`: folds the derived plan through
//!   `Store::Workflow::Procedure::Advance::Fn` in port order (`scan`, `parse`, `extract`,
//!   `lower`, `project`, `verify`, `settle`).
//! - Refuses a failing `Rest facts` command by name and stops the fold so later
//!   steps stay `Pending` (mechanism: `Result` carrying the command and exit).
//! - `Infer::Handler_For(<Hook>)`: resolves every
//!   `Store::Workflow::Procedure::Infer_Handlers::Const` hook and returns `None` for `retire`
//!   and unknown hooks.
//! - Every declared infer hook dispatches through `Handler_For` and the runner:
//!   a one-step plan for each hook is marked `Ran` or `Refused`, never refused
//!   as an unknown hook.
//! - `MUST` refuse an absent upstream root, an absent store, and an absent
//!   source module, naming the cause.
//!
//! ## Limits
//!
//! - Proves only the fixture contexts and temporary directories here; it does
//!   not run a real upstream scan or build a store from real input.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: the test functions share the `Planned`, `Context` and
//! `DispatchContext` fixtures.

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

#[path = "Infer/Extract.rs"]
pub mod Extract;

#[path = "Infer/Plan.rs"]
pub mod Plan;

#[path = "Infer/Support.rs"]
pub mod Support;
