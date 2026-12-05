
//! # Eliminate::Stats: what one inlining run did
//!
//! ## What this is
//!
//! Three counters: how many files were read, how many were rewritten, and
//! how many bindings were removed across all of them.
//!
//! ## Why it exists
//!
//! The verb prints the totals under `--Verbose` and `--DryRun`, and the
//! counters are the only evidence a run touched anything at all.
//!
//! ## What it refuses
//!
//! - A per-file record: the totals are the answer, not a log.
//! - A hidden count: a rewritten file is always counted.

/// The totals one inlining run reports.
#[derive(Debug, Default)]
pub struct Struct {
	/// How many files the run read.
	pub FilesProcessed:usize,

	/// How many files the run rewrote.
	pub FilesModified:usize,

	/// How many bindings the run removed.
	pub BindingsInlined:usize,
}
