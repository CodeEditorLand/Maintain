//! # Build::Coordinator::Vocabulary::Record_Kind: closed outcome vocabulary of one ledger record

/// Closed outcome vocabulary of one ledger record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// The stage or run completed successfully.
	Completed,

	/// The stage or run failed.
	Failed,

	/// The stage or run was cancelled.
	Cancelled,

	/// The stage or run exceeded its deadline.
	Timed_Out,

	/// The stage or run was superseded by `Invalidate` or `Shutdown`.
	Invalidated,

	/// A completion arrived for an operation key or generation no longer live.
	Stale,

	/// A later stage was not started because an earlier stage did not
	/// complete.
	Skipped,
}
