//! # LibraryMaintain::Test::Static: the miner round and its gate
//!
//! ## Contract
//!
//! - `LibraryMaintain::Mine::Round::Fn(&Store, None, true) -> Result<String,
//!   String>`: over a seeded store whose checks fail, returns `Err` naming the
//!   refusal and the first diagnostic (`Rails_Current`) and writes no
//!   candidate.
//! - `LibraryMaintain::Mine::Propose::Fn(&Store, &Mined, &Candidates, DryRun)`:
//!   proposes `motif-registerFoo` once with subject `registerFoo`, status
//!   `Proposed` and gate `Rest-facts`, writes nothing under `DryRun`, and
//!   returns empty when the candidate already exists.
//! - `LibraryMaintain::Mine::Promote::Fn(&Store, &ID)`: refuses a candidate
//!   before admission; after `Admit`, writes the claimed `FactKind` row (`Node`
//!   `CallExpression`, `Arg` `0`) and claims the mined motif.
//! - `LibraryMaintain::Mine::Ignore::Fn(&Store, &Motif, &Why)`: records an
//!   `Ignore` decision with gate `review` and claims the motif; refuses an
//!   absent motif.
//! - `LibraryMaintain::Mine::Triage::Fn(&Store, &Why)`: records and claims
//!   every unclaimed motif, reporting `ignored=1` then `ignored=0` on a repeat.
//! - `LibraryMaintain::Mine::Split::Fn(&Store, Units, &Dir)` / `Eval(&Dir)`:
//!   splits six sessions identically into `Train.jsonl` and `Eval.jsonl` (each
//!   session on one side), refuses `Units == 0`, and evaluates with `chain=ok`.
//! - `MUST NOT` write under a dry run or repeat a proposed motif (mechanism:
//!   `DryRun` branches and the candidate-id filter).
//!
//! ## Limits
//!
//! - Proves one mined motif in one seeded scratch store; it does not test
//!   multiple motifs, multiple turns per session or a failing eval chain.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: `Fixture`, `Seed` and the `Template` module (the `M!` lexeme)
//! build and seed the scratch store for the six test cases.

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

/// The `M!` lexeme macro, included from `Configuration/Source/Lexeme.rs`.
#[macro_use]
#[path = "../Configuration/Source/Lexeme.rs"]
mod Template;

#[path = "Static/Cases.rs"]
pub mod Cases;

#[path = "Static/Support.rs"]
pub mod Support;
