//! # LibraryMaintain::Test::Knowledge::RoundTrip: a record survives close and reopen
//!
//! ## Contract
//!
//! - `Database::KnowledgeDatabase::Fn(<Root>)` / `Write` / drop / `Open` / `Read`: returns
//!   the exact written bytes for the metadata record.
//! - `Reader::Fn(<Root>, Scope::Enum::Map)`: returns metadata with `Derivation`
//!   equal to `"Test"`.
//! - Refuses `Reader::Fn(<Root>, Scope::Enum::Plan)` when the database has no
//!   metadata (mechanism: `Result` error).
//! - `Identity::Fn::Fn(<Profile>, <Record>)`: returns a 64-character digest.
//!
//! ## Limits
//!
//! - Uses one metadata record in a temporary file and removes it afterwards; it
//!   does not test concurrent access or other tables.
//!
//! Test harness: the two test functions share the temporary database path and
//! metadata fixture.
//!
//! Because: reopening the file proves durability beyond the writer's object;
//! the reader opens its own handle and needs the writer released.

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

#[path = "RoundTrip/Cases.rs"]
pub mod Cases;
