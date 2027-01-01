//! # CLIEliminate::Stats: what one inlining pass counted
//!
//! ## Contract
//!
//! - `CLIEliminateStatsRow`: the three totals of one pass: `FilesProcessed`, `FilesModified`
//!   and `BindingsInlined`.
//! - `Struct::default() -> Struct`: every total zero (mechanism: derived
//!   `Default`).
//!
//! ## Limits
//!
//! - Does not count a file more than once; `Run` owns the summation.
//! - Does not report which files changed; `Run` prints the per-file lines.
//!
//! Because: the counters belong to the CLI verb that prints them, not to the
//! text transform the library exposes.

/// The totals of one inlining pass.
#[derive(Debug, Default)]
pub struct CLIEliminateStatsRow {

	/// Files the walk selected and processed.
	pub FilesProcessed: usize,

	/// Files whose bytes the transform rewrote.
	pub FilesModified: usize,

	/// Bindings the transform inlined (approximate: `let` lines removed).
	pub BindingsInlined: usize,
}
