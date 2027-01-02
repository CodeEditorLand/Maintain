//! # Format: the formatting pass and the values it decides
//!
//! ## Contract
//!
//! - `Schema index:` declares the format context: the values
//!   (`Kind::FormatKindEnum`, `Outcome::FormatOutcomeRow`, `Target::Struct`),
//!   `Context` (the walk `Tree`, the ownership table `Dispatch`, the
//!   generated-file fence `Generated`), `Exclusion` (the one canonical
//!   exclusion descriptor and its formatter/editor/walk mirror projections),
//!   `Integrity` (the parser-backed structural checks, rewrite guard,
//!   source/target scans and bounded pre-external snapshot/restore backup),
//!   `Model` (`Run`, `Show`, `Report`), `Rule` (`LineEnding`, `Markdown`,
//!   `Blank`, `Keys`) and `Program` (`Shell`, `Rust`, `TypeScript`, `Python`).
//! - `MUST` route every external program through `Runtime::Command` (mechanism:
//!   `Shell`, `Rust`, `TypeScript` and `Python` call `Command::Run::Fn`).
//! - `MUST` hand each program a batch of paths, never one spawn per file
//!   (mechanism: `Batch` chunks in each program pass).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the passes.
//!   `Tests` owns the compile-time contract tests behind `#[cfg(test)]`.
//! - Does not re-implement a formatter whose behaviour is a program's opinion;
//!   `LineEnding`, `Markdown`, `Blank` and `Keys` are the rules written here.

#[macro_use]
pub mod Lexeme;

pub mod Context;

pub mod Exclusion;

pub mod Integrity;

pub mod Kind;

pub mod Model;

pub mod Outcome;

pub mod Program;

pub mod Rule;

pub mod Target;

pub mod Write;

#[cfg(test)]
mod Tests;
