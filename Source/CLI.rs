//! # CLI: the one PascalCase parser and its dispatch
//!
//! ## What this is
//!
//! The command surface of `Maintain`: one verb enum, one root parser, one
//! dispatch function, and the three sub-parsers the legacy paths still
//! accept (build, run, eliminate).
//!
//! ## Why it exists
//!
//! The surface is one place, so a verb cannot exist in the parser and be
//! missing from the dispatcher. Every command, long flag and value-enum
//! spelling is PascalCase, stated explicitly in the derive attributes
//! rather than derived from the identifier.
//!
//! ## What it refuses
//!
//! - A kebab-case or snake_case spelling on the command surface.
//! - `rename_all`: the explicit `#[command(name = ...)]`, `#[arg(long = ...)]`
//!   and `#[value(name = ...)]` forms are the only ones used.
//! - A second dispatcher beside `Run`.
//!
//! Schema index: `CLI` declares the verb surface and its dispatch.

pub mod Build;

pub mod Eliminate;

pub mod Root;

pub mod Run;

pub mod Verb;

pub mod Version;
