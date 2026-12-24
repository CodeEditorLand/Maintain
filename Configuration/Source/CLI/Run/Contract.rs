//! # CLI::Run::Contract: the run parser, its subcommands and the dispatcher
//!
//! ## Contract
//!
//! - Declares `Argument` (the run argument set), `Verb` (the run subcommands),
//!   `Dispatch` (the `CLI::Verb::Enum` dispatcher) and the `ReadFile` and
//!   `ShowRecord` helpers.
//! - `MUST` the dispatcher `Dispatch::Fn` cover every `CLI::Verb::Enum` variant
//!   with a named arm (mechanism: exhaustive `match`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each leaf owns its
//!   contract.
//!
//! Schema index: `Contract` declares the run surface.

pub mod Argument;

pub mod Dispatch;

pub mod ReadFile;

pub mod ShowRecord;

pub mod Verb;
