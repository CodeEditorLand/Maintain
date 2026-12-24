//! # LibraryMaintain::Test::Format::Generated: a projection leaves the run because of what it says
//!
//! ## Contract
//!
//! - `Tree::Fn(<Root>) -> Result<Vec<...>, ...>`: over the fixture, returns
//!   exactly `Model/Handwritten.md`, `Module.rs` and `Script/Up.sh`.
//! - `MUST` drop a Markdown file carrying the `Model` stamp and a Rust file
//!   carrying the `Mountain Build` stamp, wherever they sit.
//! - `Generated::Fn(<At>) -> bool` is `true` for a generated Rust tile and a
//!   fenced Markdown asset whose stamp lies beyond the first 512 bytes, and
//!   `Tree::Fn` drops both.
//! - `MUST` keep a hand-written Markdown file inside a `Model` directory and
//!   report it as `Kind::Enum::Markdown`.
//!
//! ## Limits
//!
//! - Proves the stamp shapes written by this tree, including a long documented
//!   header past 512 bytes; it does not test other generators or a stamped file
//!   in a non-source extension beyond the fenced Markdown asset.
//! - The fixture lives under the system temporary directory and is removed
//!   after the walk.
//!
//! Test harness: `Fixture`, `Write` and `Relative` build and read the
//! temporary tree for `SkipsAStampAndKeepsItsNeighbour` and
//! `ClaimsAStampPastTheFirst512Bytes`.
//!
//! Because: the exclusion is a file stamp, not a path rule, so a projection
//! in any directory leaves the run.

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

#[path = "Generated/Cases.rs"]
pub mod Cases;

#[path = "Generated/Config.rs"]
pub mod Config;

#[path = "Generated/Support.rs"]
pub mod Support;
