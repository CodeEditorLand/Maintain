//! # LibraryMaintain::Test::Repository::Gitlink::Sync::Absorb: the embedded store moves and the pointer follows
//!
//! ## Contract
//!
//! - `LibraryMaintain::Repository::Gitlink::Sync::Absorb::Fn(<At>, false) -> Result<String,
//!   Error>`: over a parent with one initialised submodule whose `.git` is a
//!   real directory, reports `absorbed 1`, moves the store to
//!   `.git/modules/Sub`, leaves a `gitdir:` pointer in `Sub/.git` and writes
//!   `core.worktree`, so the reopened store resolves to the moved store with
//!   `Sub` as its work tree.
//! - `MUST` report `absorbed 0` and `1 already` on a second run once `.git` is
//!   a pointer file (mechanism: the report assertions).
//! - Refuses a wrong relative pointer or a missing `core.worktree`: the
//!   reopened-store and work-tree assertions fail (mechanism: `assert_eq!`).
//!
//! ## Limits
//!
//! - Proves one submodule in one scratch repository; it does not test the
//!   existing-store refusal, a dry run, or more than one submodule.
//! - Scratch directories live under the system temporary directory and are
//!   removed at the end of the test.
//!
//! Test harness: `Scratch`, `Opened` and `Commit` build the scratch parent
//! and submodule for `moves_the_store_and_leaves_a_working_pointer`.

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

#[path = "Absorb/Cases.rs"]
pub mod Cases;

#[path = "Absorb/Support.rs"]
pub mod Support;
