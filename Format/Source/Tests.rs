//! # Format::Tests: contract tests for the Format pass, its rules, exclusions and programs
//!
//! ## Contract
//!
//! - `Context`: `Dispatch` maps each claimed extension to its one pass,
//!   `Generated` claims a generator stamp only inside the file head, and `Tree`
//!   prunes the exclusion descriptor's names, suffixes and vendored forks while
//!   pairing every remaining file with its passes by sorted path.
//! - `Exclusion`: `Prune`, `Suffix` and `Vendored` are predicates over the one
//!   descriptor, `Render` projects every descriptor entry and sorts the
//!   settings map keys, and `Digest` names the versioned canonical source
//!   identity.
//! - `Model`: `Show` orders and names all six passes and tallies targets by
//!   pass; `Report` keeps targets and outcomes separate and wraps as its
//!   Container row.
//! - `Outcome`: `Changed`, `Unchanged` and `Skipped` record one pass over one
//!   file and wrap as the canonical `FormatOutcomeRow` Container row.
//! - `Program`: an empty path list spawns no formatter, and the Rust chunker
//!   keeps every call under its path budget.
//! - `Rule`: `LineEnding`, `Markdown`, `Keys` and `Blank` classify their files
//!   into changed, unchanged and skipped outcomes at the file boundary.
//! - `Target`: one file and its one pass wrap as the canonical `FormatTarget`
//!   Container row.
//! - `Write`: writes complete bytes and returns the missing-parent I/O error.
//!
//! ## Limits
//!
//! - Writes only temporary fixtures under the system temporary directory and
//!   removes them after each test; never writes the repository, its caches or
//!   the folded projections. `Exclusion` owns its module-local validation
//!   negative controls in `Exclusion/Tests.rs` and `Kind` owns its pass
//!   declaration negative controls in `Kind/Tests.rs`; `Rule/Keys/Transform`
//!   and `Rule/Blank/Rust/Support/Scan/Read` own their scanner unit tests.
//!
//! Schema index: `Tests` declares the `Context`, `Exclusion`, `Model`,
//! `Outcome`, `Program`, `Rule`, `Target` and `Write` test categories.

pub mod Context;

pub mod Exclusion;

pub mod Model;

pub mod Outcome;

pub mod Program;

pub mod Rule;

pub mod Target;

pub mod Write;
