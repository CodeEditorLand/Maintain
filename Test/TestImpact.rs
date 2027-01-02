//! # TestImpact: incremental test selection and cached pass outcomes
//!
//! ## Contract
//!
//! - `Test::Impact::Build` on a scratch Land root selects only affected Rust
//!   integration/library test anchors, vitest suites and TypeScript script
//!   checks through `Validate::Select`; unchanged input returns
//!   `Mode::Unchanged` with no suite; an unmapped changed file falls back to
//!   the complete suite (`Mode::Full`); an owner request selects the owned
//!   vitest suites and TypeScript project; every matrix negative control is
//!   flagged `Negative_Controls`.
//! - `Test::Impact::Cached` / `Record` reuse the shared `Validate::Incremental`
//!   stage cache under namespace `maintain-test`: a recorded pass is cached for
//!   the exact input, owner, test and configuration digests; changing the test
//!   file, another file in the owner tree, the suite filters or the check mode
//!   invalidates it.
//! - `Test::Impact::Run_With` never caches a failing outcome, re-runs after a
//!   failure or an input change, skips only a verified cached pass, always
//!   executes a negative control without consulting the cache, and always
//!   executes an uncacheable suite.
//! - Full and release plans select the complete Rust, vitest and TypeScript
//!   suites and never reuse or record the outcome cache.
//! - `Validate::Incremental::{Run_Outcome,Outcomes,Content_Digest}` is the one
//!   shared outcome owner: Validate, Gate and Test pass outcomes appear in one
//!   ledger view, a pass is reused on identical identity, a changed input
//!   invalidates it, and a failed outcome is never recorded and always reruns.
//! - `Test::Shard::Run` delegates unchanged and dry-run plans to `Test::Impact`
//!   and keeps shard partition grouping deterministic and memory-bounded.
//! - `Test::Impact::Emit_Metrics` persists the unified performance metrics
//!   report (`Performance::Metrics::Store::Report::Read`) with `Verification`
//!   test/shard counts, shared `Outcomes` ledger counts, test
//!   selection/execution and Full/Release flags; failed runs persist failure
//!   telemetry and an unchanged plan leaves the stored report untouched.
//! - `MUST` use temporary directories only and serialize environment mutation
//!   through one guard that restores every variable.
//!
//! ## Limits
//!
//! - The injected runner proves selection and cache behavior without spawning
//!   cargo, pnpm or tsrs; the real runners are exercised by the deferred
//!   verification phase.
//!
//! Test harness: `Support` (`Manifest`, `Temp`, `TypeScript_Suite`,
//! `Write_Manifests`) holds the shared helpers; each leaf imports them in its
//! footer.
//!
//! The target is a router: `Selection`, `Cache`, `Shard`, `Metrics`, `Prune`,
//! `Bypass` and `Support` declare one module per leaf.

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

#[path = "TestImpact/Selection.rs"]
pub mod Selection;

#[path = "TestImpact/Cache.rs"]
pub mod Cache;

#[path = "TestImpact/Shard.rs"]
pub mod Shard;

#[path = "TestImpact/Metrics.rs"]
pub mod Metrics;

#[path = "TestImpact/Prune.rs"]
pub mod Prune;

#[path = "TestImpact/Bypass.rs"]
pub mod Bypass;

#[path = "TestImpact/Support.rs"]
pub mod Support;
