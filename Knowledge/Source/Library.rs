//! # Knowledge: the typed knowledge-database leaf of Maintain
//!
//! ## Contract
//!
//! - Declares the lower knowledge-database owners: `Database` (one file, one
//!   writer), `Export` (what a generation produced), `ReadOnly` (one file
//!   opened without the right to write), `Record` (the record families),
//!   `Scope` (which database a record belongs to) and `Reader` (open one
//!   Plan/Export database read-only and validate its metadata).
//! - `MUST` keep every owner reachable from `Maintain` and `Codegen` through
//!   the external crate path (`::Knowledge::<Child>`); Maintain's `Knowledge`
//!   keeps the higher contexts (`Flow`, `Cycle`, `Store::{Identity,
//!   Reconcile}`).
//! - `MUST NOT` depend on `Maintain`; the records are typed data over redb.
//!
//! ## Limits
//!
//! - Does not own the higher knowledge loop (`Round`, `Claim`, `Placement`,
//!   `Pages`, `Workaround`, `Ingest`, `Publish`, `Ask`, `Dispatch`,
//!   `Duplicate`) or reconciliation; Maintain keeps those.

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

#[macro_use]
pub mod Lexeme;

pub mod Database;

pub mod Export;

pub mod Identity;

pub mod ReadOnly;

pub mod Reader;

pub mod Record;

pub mod Scope;
