//! # CLI: the one PascalCase parser and its dispatch
//!
//! ## Contract
//!
//! - Declares the command surface children: `Build`, `Root`, `Run`, `Verb` and
//!   `Version`; the `Eliminate` argument set lives in the `CLIEliminate` leaf
//!   crate.
//! - `MUST` every command, long flag and value-enum spelling on the surface is
//!   PascalCase and stated explicitly, without `rename_all`.
//! - `MUST` one verb enum, one root parser and one dispatcher own the surface.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index; the children own the
//!   parser, verb enum and dispatch.
//!
//! Schema index: `CLI` declares the verb surface and its dispatch.

pub mod Build;

pub mod Root;

pub mod Run;

pub mod Verb;

pub mod Version;
