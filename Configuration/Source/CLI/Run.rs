//! # CLI::Run: the run verb surface and its dispatch categories
//!
//! ## Contract
//!
//! - Declares the run categories: `Contract` (the run parser, its subcommands
//!   and the dispatcher), `Generate`, `Inspect`, `Knowledge`, `Operations`,
//!   `Planning` and `Workspace`.
//! - `MUST` the dispatcher `CLI::Run::Contract::Dispatch::Fn` cover every
//!   `CLI::Verb::Enum` variant with a named arm (mechanism: exhaustive
//!   `match`).
//! - `MUST` every handler own one `CLI::Verb::Enum` arm; the categories group
//!   them by domain.
//! - `Fn`: the stable entry point the shared `Hosted::CLI_Main!` macro calls;
//!   it re-exports `Contract::Dispatch::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; the children own the
//!   parser, verb enum, dispatch and handlers.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Schema index: `Run` declares the run surface and its categories, and
//! re-exports the dispatcher as `Fn` for the shared entry-point macro.

pub mod Contract;

pub mod Generate;

pub mod Inspect;

pub mod Knowledge;

pub mod Operations;

pub mod Planning;

pub mod Workspace;

pub use Contract::Dispatch::Fn;
