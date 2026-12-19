//! # Eliminate: inline single-use Rust `let` bindings
//!
//! ## Contract
//!
//! - `Schema index`: declares the AST inliner's stages: `Error`, `Fallback`,
//!   `Format`, `Options`, `Process`, `Result`, `Run`, `Stats`, `Transform`
//!   and `TypeScript`.
//! - `MUST` inline only a `let` binding read exactly once that passes the
//!   safety predicates: small, free of `unsafe`, with every free variable
//!   live at the use site, and not moved past another statement unless its
//!   initialiser is pure (mechanism: `Transform::Eligible`).
//! - `MUST` keep a non-pure initialiser out of a loop or closure body, and a
//!   closure capture to a literal or bare path (mechanism:
//!   `Transform::Eligible`).
//! - `MUST` preserve every byte the default path does not rewrite (mechanism:
//!   `Transform::Preserve`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Run` owns the verb and
//!   `Process` owns the walk.
//!
//! Because: a binding read once is a name the reader holds for no reason.
//!
//! Schema index: `Eliminate` declares the single-use inliner.

pub mod Error;

pub mod Fallback;

pub mod Format;

pub mod Options;

pub mod Process;

pub mod Result;

pub mod Run;

pub mod Stats;

pub mod Transform;

pub mod TypeScript;
