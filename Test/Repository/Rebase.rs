//! # LibraryMaintain::Test::Repository::Upkeep::Mirror::Rebase: the patch is replayed, the work tree is not switched
//!
//! ## Contract
//!
//! - `LibraryMaintain::Repository::Upkeep::Mirror::Rebase::Fn(&At, true, false)
//!   -> Result<(), Error>`: over a scratch repository with `Current` ahead and
//!   one patch on `Integration`, replays the patch onto `Current` as a new
//!   commit, keeps `A.txt`, `B.txt` and `C.txt`, leaves `Current` and `HEAD`
//!   unchanged and does not check the work tree out onto the patch.
//! - `MUST` fast-forward `Integration` to `Current` when it has no own commits
//!   (mechanism: `Tip` equality assertion).
//! - `MUST` keep `Integration` checked out and move its work tree along when
//!   the repository stands on it (mechanism: `HEAD` shorthand and file
//!   assertions).
//! - `MUST NOT` move `Integration` or leave rebase state on a conflicting
//!   replay (mechanism: `Tip` equality and `RepositoryState::Clean`
//!   assertions).
//!
//! ## Limits
//!
//! - Proves the branch and work-tree outcomes on one scratch repository per
//!   case; it does not test multiple repositories, dry-run output or a dirty
//!   work tree refusal.
//!
//! Test harness: `Scratch`, `Opened`, `Commit`, `Branch`, `Tip` and `Has`
//! build and read the scratch repositories for the four test cases.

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

#[path = "Rebase/Cases.rs"]
pub mod Cases;

#[path = "Rebase/Support.rs"]
pub mod Support;
