//! # Repository::Short: the seven-character commit a report prints
//!
//! ## What this is
//!
//! The short form of a commit ID, used by every report line that names one.
//!
//! ## Why it exists
//!
//! `Pin` and `Save` each carried a private copy, and `Reset` sliced the
//! string inline. One definition means every report shows the same width,
//! and a commit is never printed at two lengths in one run.
//!
//! ## What it refuses
//!
//! - A variable width: a `git2::Oid` always renders as forty hexadecimal
//!   characters, so the seven-character slice cannot be short.
//!
//! Implementation detail: `Fn` is the only function here.

/// The short form of a commit, for a report line.
pub fn Fn(Id:git2::Oid) -> String { Id.to_string()[..7].to_string() }
