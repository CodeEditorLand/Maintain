//! # Registry::Codegen: codegen verb descriptors, verb table, lookups and dispatch
//!
//! ## Contract
//!
//! - `Verb::Struct`: one codegen verb row (enum variant, clap help, build order
//!   or explicit non-operation classification, enum order, dispatch).
//! - `Table`: the one authored `Define_Codegen_Verb_Table!` declaration and the
//!   generated `VerbTable` (clap `Enum`, `Operations::Const` and `Rows`).
//! - `Verbs::Fn`: every `Registry::Codegen::Table::VerbTable::Enum` variant in clap enum
//!   order with `Enum_Order` filled from row position.
//! - `Find::Fn`, `Help::Fn`, `Ledger_ID::Fn`: the derived lookup, helper rows
//!   and verb-owned ledger id; the operation order is the generated
//!   `Table::VerbTable::Operations::Const` read by `Codegen::Engine::All`.
//! - `Run::<Verb>::Fn`: one dispatch leaf per verb that calls the generator
//!   crate entry point.
//!
//! ## Limits
//!
//! - Metadata and dispatch only; each generator crate owns its output and the
//!   gate/validator runners stay in their own modules.

pub mod Coverage;

pub mod Find;

pub mod Help;

pub mod Ledger_ID;

pub(crate) mod Run;

pub mod Table;

pub mod Verb;

pub mod Verbs;
