//! # LibraryMaintain::Test::Knowledge::FixtureEnvironment: the store fixture's environment
//!
//! ## Contract
//!
//! - The checks live in `LibraryMaintain::Fixture::Environment` (also run by
//!   `Maintain Gate` as `FixtureEnvironment`); this target calls them one by
//!   one so a failure names the check.
//! - `Baseline`: fixture render twice is byte-identical and every ingested
//!   `Channel`/`Service` row's provenance resolves under the pinned Editor
//!   source.
//! - `Digests_Match`: every recorded `SourceSha256` equals the module file's
//!   SHA-256.
//! - `Poison_Store_Row`: a tampered channel row in a scratch copy changes the
//!   fixture text, and an empty channel id is refused by the store.
//! - `Poison_Source_Byte`: one appended byte changes the digest the environment
//!   compares.
//! - `No_Test_Fixtures`: no ingested `Channel` or `Service` row comes from a
//!   test path (`test`/`tests`/`__tests__` segment, `*.test.ts` name).
//! - `Poison_Table`: every row of `Environment::Poisons()` runs over a scratch
//!   copy; semantic poisons (`tamper-store-row`, `empty-channel-id`,
//!   `digest-mismatch`, `missing-module`, `line-past-end`, `test-path-row`,
//!   `duplicate-row`, `truncated-store`) are detected and cosmetic poisons
//!   (`append-comment`, `append-whitespace`) leave extracted facts unchanged.
//!
//! ## Limits
//!
//! - Reads the current store; a missing store reports `NotEvaluated`.
//! - Does not re-run ingestion; the store is the fixture source.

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

#[path = "FixtureEnvironment/Baseline.rs"]
pub mod Baseline;

#[path = "FixtureEnvironment/Fixture.rs"]
pub mod Fixture;

#[path = "FixtureEnvironment/Poison.rs"]
pub mod Poison;

#[path = "FixtureEnvironment/Support.rs"]
pub mod Support;
