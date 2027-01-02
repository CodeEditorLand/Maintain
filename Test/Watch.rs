//! # Watch: filesystem-change-driven incremental loop mapping and invalidation
//!
//! ## Contract
//!
//! - `Build::Watch::Normalize::Fn`/`Skipped`/`Batch` normalize absolute, relative
//!   and backslash paths to root-relative slash paths, drop outside, traversal,
//!   `.git`, generated, Knowledge store and default ignored paths, and
//!   deduplicate/sort the remaining batch.
//! - `Build::Watch::Map::Fn` maps changed files to affected stages through
//!   `Build::Pipeline::Graph::Affected::Fn`, to verification checks and knowledge shards
//!   through `Validate::Select::Build_With_Changed`, and to test suites through
//!   `Test::Impact::Build`; an unmapped file falls back to every semantic stage
//!   and the full verification matrix; an empty batch is unchanged.
//! - `Build::Watch::Run_With::Fn` runs only the planned stages in DAG order under
//!   the single-builder lock, then the selected verification and test
//!   executors; a busy lock refuses before any executor runs; a dry run invokes
//!   no executor.
//! - `Build::Watch::Loop::Struct` wraps `Hosted::Watch::Session::Session`: ignored paths are
//!   refused, a stale timer generation is `Stale`, `Flush` maps and runs the
//!   pending events, and `Dispose` closes the scope.
//! - `MUST` map read-only against the checkout root and use temporary
//!   directories only for lock tests; no stage body, validator or test suite
//!   runs.
//!
//! ## Limits
//!
//! - Mapping is declaration-level; the real stage, gate, validator and test
//!   bodies are exercised by the deferred verification phase.
//!
//! Test harness: `Support` (`Gate_Plan`, `Repo_Root`, `Temp_Root`) holds the
//! shared helpers; each leaf imports them in its footer.
//!
//! The target is a router: `Cycle`, `Loop`, `Normalize`, `Plan`, `Report`,
//! `Run`, `Scenario` and `Support` declare one module per leaf.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "Watch/Cycle.rs"]
pub mod Cycle;

#[path = "Watch/Loop.rs"]
pub mod Loop;

#[path = "Watch/Normalize.rs"]
pub mod Normalize;

#[path = "Watch/Plan.rs"]
pub mod Plan;

#[path = "Watch/Report.rs"]
pub mod Report;

#[path = "Watch/Run.rs"]
pub mod Run;

#[path = "Watch/Scenario.rs"]
pub mod Scenario;

#[path = "Watch/Support.rs"]
pub mod Support;
