//! # Scenario: selftests of the Rust scenario runner core
//!
//! ## Contract
//!
//! - `Parses_Every_Builtin_Scenario`: every embedded TOML definition parses
//!   through `Scenario::Builtin::All`, keeps its schema identifier and has a
//!   non-empty step list.
//! - `Emits_The_Scenario_Schema_Artifact`: `Schema::JSON` emits the
//!   `land.scenario-runner.schema/1` JSON Schema with the closed action
//!   vocabulary.
//! - `Runs_The_No_Launch_Selftest_Scenario`:
//!   `Runner::Entry::Run::Fn("runner-selftest")` passes three steps, skips one
//!   and finalizes a `PASS` report with the external
//!   `land.scenario-runner.report/1` schema.
//! - `Runs_The_Typed_Assertion_Negative_Control`: `Runner::Entry::Run::Fn(
//!   "runner-negative-control")` passes every step (wrong assertions and broken
//!   conformance fixtures invert through `Expect = "fail"`) and records one
//!   `land.verification.outcome/1` document per typed `assert` and
//!   `conformance-assert` step; the raw outcome verdicts match the declared
//!   positive/negative step counts.
//! - `Evaluates_Typed_Assertion_Rules`: the pure `Assertion` owner accepts
//!   exact, ordered, multiset, count, uniqueness, existence, numeric-bounds and
//!   predicate rules and fails duplicates, wrong bounds and missing paths.
//! - `Exposes_The_Observer_Catalog`: every named CDP observer has a read-only
//!   expression.
//! - `Emits_The_Outcome_Schema_Artifact`: the standalone outcome schema carries
//!   the typed assertion vocabulary and `land.verification.outcome/1`.
//! - `Parses_The_Conformance_Scenarios`: every packaged conformance definition
//!   parses through `Schema::Parse` and uses only declared actions/arguments.
//! - `Resolves_Extension_Suite_Launch_Arguments`: the manifest
//!   `extensions.suites` launch rows resolve into the packaged app argv, with
//!   relative paths anchored to the staging root, a temporary workspace folder
//!   appended, the run-scoped `--user-data-dir` added and a missing launch
//!   contract refused.
//! - `Parses_The_Last_Run_Segment`: the segment parser takes the last host
//!   start, counts failed activations, proposal violations and git errors and
//!   ignores an earlier run.
//! - `Builds_And_Validates_The_Parity_Environment`: the launch-environment
//!   contract accepts snapshot/live environments and refuses forbidden keys.
//! - `Composes_The_Conformance_Child_Environment`: the validated conformance
//!   map stays at its five allowed keys, the platform runtime baseline is a
//!   closed allowlist disjoint from the forbidden and validated keys, and
//!   `Compose` overlays the validated map over it.
//! - `MUST` stay no-launch: every test runs in-process without starting a
//!   process, opening a socket or writing a report file.
//!
//! ## Limits
//!
//! - Covers the schema, the declarative executor, the pure log parser and the
//!   launch-environment contract; adapters are covered by the external
//!   extracted parity harness until the build hold is lifted.
//!
//! Test harness: every leaf is self-contained and imports only its own
//! footer dependencies; no shared helper module exists.
//!
//! The target is a router: `Assertion`, `Builtin`, `Conformance`, `Log`,
//! `Observer`, `ProductionParity`, `Runner` and `Schema` declare one module per
//! leaf.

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

#[path = "Scenario/Assertion.rs"]
pub mod Assertion;

#[path = "Scenario/Builtin.rs"]
pub mod Builtin;

#[path = "Scenario/Conformance.rs"]
pub mod Conformance;

#[path = "Scenario/Log.rs"]
pub mod Log;

#[path = "Scenario/Observer.rs"]
pub mod Observer;

#[path = "Scenario/ProductionParity.rs"]
pub mod ProductionParity;

#[path = "Scenario/Runner.rs"]
pub mod Runner;

#[path = "Scenario/Schema.rs"]
pub mod Schema;
