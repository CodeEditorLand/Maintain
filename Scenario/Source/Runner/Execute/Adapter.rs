//! # Scenario::Runner::Execute::Adapter: observer, REPL, CDP, workbench-command and HTTP actions
//!
//! ## Contract
//!
//! - Declares the adapter actions: `Observe` (CDP observer evaluation with
//!   readiness polling), `ReplRequest` and `ReplEvaluate` (DebugREPL requests
//!   and JavaScript evaluation), `CDPEvaluate` (expression evaluation over
//!   CDP), `WorkbenchCommand` (workbench command through the REPL facade, the
//!   SCM resource-state script or the CDP facade) and `HTTPGet` (one bounded
//!   HTTP GET).
//! - Every action records its observation in `State.Observations` and applies
//!   the optional typed assertions through `Step::Assertion::Apply::Fn`.
//! - `DryRun` returns `Skip` before any connection or HTTP fetch.
//!
//! ## Limits
//!
//! - No socket, child process or report format of its own; side effects route
//!   through `Scenario::Adapter`, `Scenario::Observer` or
//!   `Scenario::Assertion`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CDPEvaluate;

pub mod HTTPGet;

pub mod Observe;

pub mod ReplEvaluate;

pub mod ReplRequest;

pub mod WorkbenchCommand;
