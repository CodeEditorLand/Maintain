//! # Format::Exclusion: the one canonical exclusion descriptor and its mirror projections
//!
//! ## Contract
//!
//! - `Source`: the one authored table of exclusion concepts; each row carries
//!   its exact projection into `.prettierignore`, `rustfmt.toml`,
//!   `.vscode/settings.json` (`files.exclude`, `files.watcherExclude`,
//!   `formatFiles.*`, `search.exclude`) and the Format walk (`Prune`, `Suffix`,
//!   `Vendored`).
//! - `Render` renders every mirror from `Source`; `Digest` owns the semantic
//!   input identity; `Validate` owns the descriptor invariants; `Project`
//!   writes the digest-keyed write-if-changed projections; `Prune`, `Suffix`
//!   and `Vendored` are the walk predicates.
//! - `MUST` be the only authored exclusion source: `Maintain Format` refreshes
//!   the mirrors before its walk, `Maintain Template` folds the same
//!   projection, and `TemplateCheck` verifies freshness in `Maintain Gate`.
//!
//! ## Limits
//!
//! - Does not format files, run external formatters or author non-exclusion
//!   settings.
//!
//! Schema index: `Exclusion` declares its model, source, render, digest,
//! validate, project, walk predicate leaves and the module-local `Tests`
//! negative controls.

/// Provenance producer named by the generated exclusion mirrors.
pub const Generator_ID: &str = "Maintain Format";

/// Domain id recorded for the generated exclusion mirrors.
pub const Domain_ID: &str = "Maintain.Format.Exclusion";

/// Exact regeneration command for the generated exclusion mirrors.
pub const Regen: &str = "cargo run -q -p Maintain -- Format";

pub mod Digest;

pub mod Model;

pub mod Project;

pub mod Prune;

pub mod Render;

pub mod Source;

pub mod Suffix;

pub mod Validate;

#[cfg(test)]
mod Tests;

pub mod Vendored;
