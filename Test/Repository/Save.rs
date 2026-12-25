//! # LibraryMaintain::Test::Repository::Upkeep::Commit::Save: the staged bytes are what gets committed
//!
//! ## Contract
//!
//! - `LibraryMaintain::Repository::Upkeep::Commit::Save::Fn(&At, true, false)
//!   -> Result<(), Error>`: commits the index, not the work tree: with two
//!   staged files and an unstaged edit to `Both.txt`, the committed blob
//!   carries the staged bytes `"staged\n"`, and the author's index still has
//!   two entries.
//! - `MUST NOT` create a commit when nothing is staged (mechanism:
//!   `parent_count` assertion on `HEAD`).
//! - Refuses a commit built from work-tree bytes or a replaced index: the blob
//!   content and index-length assertions fail (mechanism: `assert_eq!`).
//!
//! ## Limits
//!
//! - Proves one staged repository and one clean repository; it does not test a
//!   conflicted index, push/pull or the multi-directory grouping.
//! - Scratch directories live under the system temporary directory and are
//!   removed at the end of each test.
//!
//! Test harness: `Scratch` and `Opened` build the scratch repository for the
//! two test cases.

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

#[path = "Save/Cases.rs"]
pub mod Cases;

#[path = "Save/Support.rs"]
pub mod Support;
