//! # Build::Driver::Substitute: the substitution procedure's functional driver
//!
//! ## Contract
//!
//! - `Context`, `Outcome` and `Handler`: the hook input, hook output and
//!   `fn(&Context) -> Result<Outcome, String>` handler type.
//! - `Handler_For(&str) -> Option<Handler>`: resolves the six non-retire hooks
//!   `resolve`, `contract`, `lower`, `wire`, `verify` and `settle`, or returns
//!   `None`.
//! - `Run(&[Store::Workflow::Step::Type], &Context) ->
//!   (Vec<Store::Workflow::Step::Type>, Result<(), String>)`: folds the plan
//!   through `Store::Workflow::Procedure::Advance::Fn` in order, marking `Ran`
//!   on `Ok` and `Refused` plus a stop on `Err`.
//! - `CLI(&str, bool) -> Result<(), ::Generator::Runtime::Error::Enum>`: the
//!   `Maintain Substitute --Service <ID@Module> [--DryRun]` entry point.
//! - `MUST` a dry run print the plan and change nothing.
//! - `MUST` stop on the first refusal so later steps never claim to have run.
//! - Refuses an unknown hook by name (mechanism: `match` returns `None`, then
//!   `Run` returns `Err`).
//! - Refuses a service key not declared in the store (mechanism: `Result` via
//!   `Enum::Refused`).
//! - Refuses an absent contract file on `lower`, no reaching channel and no
//!   node-declared service with node consumers on `wire`, and a diagnostic on
//!   `verify` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not own the substitution plan, transitions or receipts;
//!   `Store::Workflow::Procedure` owns them.
//! - Writes only `Target/Substitute/` files; does not create the store.
//!
//! Cohesive mechanism: the handler table, fold and CLI entry point share the
//! `Procedure/Substitute` plan and refusal format.

pub mod Contract;

pub mod Hook;

pub mod Render;

pub mod Pipeline;
