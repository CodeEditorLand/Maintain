//! # Codegen::Engine::Verb: the closed set of code-generation operations
//!
//! ## Contract
//!
//! - `Enum`: the closed set of codegen operations, including `DirectoryFence`;
//!   each variant is a selectable CLI operation. It is the clap enum generated
//!   from the one authored `Registry::Codegen::Table::VerbTable` declaration
//!   (`Define_Codegen_Verb_Table!`) together with `All::Operations::Const` and
//!   `Registry::Codegen::Verbs::Fn()`; no second hand list exists.
//! - `MUST` each variant state its `#[value(name = "...")]` spelling
//!   (mechanism: explicit attribute per variant emitted by the one
//!   declaration).
//! - Refuses a free-form operation name when clap parses the argument
//!   (mechanism: `ValueEnum` over these variants).
//!
//! ## Limits
//!
//! - Names the operation only, never its behaviour; `Codegen::Engine::Run::Fn`
//!   dispatches and each generator owns its work.
//! - Does not define the flag set; `CLI::Verb::Enum` carries `DryRun` and
//!   `Check`.
//!
//! Because: one enum lets `Codegen::Engine::Run::Fn` match exhaustively, so a
//! new generator cannot be parsed and silently ignored.

/// Closed codegen operation enum generated from
/// `Registry::Codegen::Table::VerbTable`.
pub use crate::Registry::Codegen::Table::VerbTable::Enum;
