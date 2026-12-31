//! # ServiceGraph::NormalizePath: slash-normalize a path
//!
//! ## Contract
//!
//! - `Fn(Path) -> String`: turn backslashes into `/` so Windows and POSIX runs
//!   compare equal.
//!
//! ## Limits
//!
//! - Separator replacement only; no canonicalization.

/// Slash-normalize a path so Windows and POSIX runs compare equal.
pub fn Fn(Path: &str) -> String { Hosted::Path::Slash::Fn(Path) }
