//! # CLIEliminate::Process::File::Fn: one file, read, transformed, written
//!
//! ## Contract
//!
//! - `Fn(FilePath:&Path, Options:&CLIEliminate::CLIEliminate) ->
//!   Result::Type<(Stats::CLIEliminateStatsRow, Option<String>)>`: plan the
//!   file through `Plan::Fn` (read, byte-preserving inliner, optional format),
//!   then on a non-dry run write the changed text back and invalidate the scan
//!   cache; the answer is this file's contribution and, on a dry run, the
//!   preview text.
//! - `MUST` stamp the file path onto a parse error (mechanism: `Plan::Fn`
//!   through `Refused::Fn`).
//! - `MUST NOT` print anything (mechanism: no output in this file; `Run`
//!   prints).
//! - `MUST NOT` write on a dry run (mechanism: `match Options.DryRun`).
//! - Refuses an unreadable file, a parse failure and a write failure
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not propagate across files; `Process::Propagate` owns workspace
//!   caller propagation.
//! - Returns an empty contribution and `None` when the transform made no change;
//!   a missing formatter or failed format leaves the inlined text in place
//!   (mechanism: `Plan::Fn`).
//!
//! Because: the byte-preserving inliner keeps the author's comments, which an
//! AST renderer drops, and the caller owns the printed order.

/// Transform one file and write it back unless the pass is a dry run.
///
/// The answer is what this file contributed, and - on a dry run - the text it
/// would have written. Nothing is printed here: the pass runs on the pool, so
/// the driver owns the order a reader sees.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read, the inliner fails (a parse
/// failure is stamped with `FilePath`), or the write fails.
pub(in crate::Process) fn Fn(
	FilePath: &std::path::Path,

	Options: &crate::CLIEliminateCLIEliminate,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<(
	crate::Stats::CLIEliminateStatsRow,
	Option<String>,
)> {
	let Plan = super::Plan::Fn(FilePath, Options, &[])?;

	match Plan.Stats.FilesModified == 0 {
		true => Ok((Plan.Stats, None)),

		false => {
			match Options.DryRun {
				true => Ok((Plan.Stats, Some(Plan.Text))),

				false => {
					Hosted::File::Writes::WriteChanged::Fn(FilePath, &Plan.Text)
						.map_err(std::io::Error::other)?;

					let _ = Hosted::Scan::Cache::Invalidate_Any(FilePath);

					Ok((Plan.Stats, None))
				},
			}
		},
	}
}
