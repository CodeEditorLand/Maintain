//! # Facts: Maintain adapters over the shared `Generator::Facts` owner
//!
//! ## Contract
//!
//! - `Check`, `Ensure`, `Rest` and `Read_Only` are thin Maintain adapters over
//!   `Generator::Facts` (the single freshness/ensure/runner owner): `Check`
//!   delegates the report, `Ensure` injects Maintain's stage-cached Rest
//!   runner, `Rest` keeps the task-417 `Rest::CLI::Run::Inspect::Fact::Stage`
//!   probe and delegates the spawn, and `Read_Only` delegates the thread-local
//!   guard.
//! - `Prelude` and `Proactor` (behind the `Reactor` feature) wire the shared
//!   derivation prelude and the opt-in proactor session over the adapters; the
//!   leaf crate forwards its `Reactor` feature to the optional `Reactor` and
//!   `tokio` dependencies.
//! - `MUST NOT` duplicate freshness, ensure, spawn or read-only logic here.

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

pub mod Check;

pub mod Ensure;

pub mod Prelude;

#[cfg(feature = "Reactor")]
pub mod Proactor;

pub mod Read_Only;

pub mod Rest;

/// Staged fact directory relative to the Land root.
pub const Directory: &str = ::Generator::Facts::Directory;

/// Upstream TypeScript source root relative to the Land root.
pub const Source_Root: &str = ::Generator::Facts::Source_Root;

/// Store-backed fact tables whose rows carry `Module` + `SourceSHA256`.
pub const Source_Tables: &[&str] = ::Generator::Facts::Source_Tables;

/// Store-backed fact table checked only by the deep check (large table).
pub const Deep_Tables: &[&str] = ::Generator::Facts::Deep_Tables;
