//! # Scenario::Runner::Execute: execute one typed step action
//!
//! ## Contract
//!
//! - Declares the `Action` dispatcher leaf `Fn` and the action categories
//!   `Assertion` (note and typed assertion actions), `Adapter` (observer, REPL,
//!   CDP, workbench-command and HTTP actions), `Process` (one-shot, owned,
//!   packaged and extension-suite launches), `Fixture` (workspace, extension
//!   and Git fixtures and Git stage/unstage/observe), `Log` (log locate and
//!   analyze), `Parity` (package binding and production-parity
//!   environment/package/extension/plan/report actions) and `Diagnostics`
//!   (shared diagnostic registry snapshot).
//! - `Fn::Fn(Step, Context, State) -> Outcome::Struct`: matches `Step.Action`
//!   and delegates to the one handler leaf for that action.
//! - `DryRun` suppresses every mutating or launching action with `SKIP`; pure
//!   plan and log steps still execute.
//!
//! ## Limits
//!
//! - Declares no report format, socket or child process of its own; side
//!   effects route through `Scenario::Adapter`, `Scenario::Fixture`,
//!   `Scenario::Log` or `Scenario::ProductionParity`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Adapter;

pub mod Assertion;

pub mod Diagnostics;

pub mod Fixture;

pub mod Fn;

pub mod Log;

pub mod Parity;

pub mod Process;
