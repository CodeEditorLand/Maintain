//! # LibraryMaintain::Test::Identity::Query: memoised query agrees with the pure kernel
//!
//! ## Contract
//!
//! - `Build::Fn(<Database>, <Input>)`: equals `Fingerprint::Fn(<Record>)` for
//!   the same record on a fresh store.
//! - `MUST` return the same key from two fresh databases, return the same key
//!   on a repeated query, and move the key when the record is changed.
//! - `MUST` equal the pure kernel after the record changes.
//!
//! ## Limits
//!
//! - Runs on the current checkout's captured record, not a pinned commit.
//! - Does not test cache invalidation beyond setting a new record, or query
//!   persistence across processes.
//!
//! Test harness: the four test functions share the `Environment` and `Record`
//! fixtures.
//!
//! Because: Salsa is only safe if it changes when the derivation runs and
//! never what it produces; a memoised answer must equal the direct kernel.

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

#[path = "Query/Cases.rs"]
pub mod Cases;

#[path = "Query/Support.rs"]
pub mod Support;
