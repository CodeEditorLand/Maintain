//! # CLIEliminate::Process::Run: walk the tree, propagate promoted async callers and rewrite it
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, Pattern:&str, Options:&Options::Struct) ->
//!   Result::Type<Stats::CLIEliminateStatsRow>`: compile the matcher, collect
//!   the selected files, plan and propagate them through `Propagate::Fn`, print
//!   refused-promotion records, per-file `--Verbose` lines and dry-run previews
//!   in deterministic order, write changed files when not a dry run, and return
//!   the summed totals.
//! - `MUST` process every collected path and count it once (mechanism:
//!   `Propagate::Fn` selected rows).
//! - `MUST` write only when `Options.DryRun` is false (mechanism: `match`).
//! - `MUST NOT` let a worker print; this module owns the output order.
//! - Refuses an invalid pattern, a per-file failure and a write failure
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A `--DryRun` preview covers every selected or caller file the plan would
//!   write.
//! - A blocked promotion is refused (its origin file keeps its static import) and
//!   reported as a `Warn` record; the remaining promotions still propagate.

/// Discover the files the pattern selects, propagate promoted exports and write.
///
/// # Errors
///
/// Returns `Err` when the pattern does not compile, a file's pass fails or a
/// write fails.
pub fn Fn(
	Root: &Path,

	Pattern: &str,

	Options: &crate::CLIEliminateCLIEliminate,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<
	crate::Stats::CLIEliminateStatsRow,
> {
	let Matcher = super::Glob::Fn(Pattern)?;

	let Files = super::Collect::Fn::Fn(Root, &Matcher);

	let Outcome = super::Propagate::Fn(&Files, Options)?;

	for Message in &Outcome.Refused {
		Report::Warn::Fn("eliminate promotion", Word::Skipped, Message.as_str());
	}

	let mut Totals = crate::Stats::CLIEliminateStatsRow::default();

	for File in Outcome.Files {
		Totals.BindingsInlined += File.Bindings;

		match File.Modified {
			true => {
				match Options.Verbose {
					true => {
						let Count = match File.Selected {
							true => format!(
								"{} binding(s) inlined",
								File.Bindings
							),

							false => "async callers propagated".to_string(),
						};

						Report::Detail::Fn(
							Word::Changed,
							&[&File.FilePath.display().to_string(), &Count],
						);
					},

					false => {},
				}

				match Options.DryRun {
					true => {
						println!(
							"--- {} (dry-run, not written) ---\n{}",
							File.FilePath.display(),
							File.Text
						);
					},

					false => {
						Hosted::File::Writes::WriteChanged::Fn(&File.FilePath, &File.Text)
							.map_err(std::io::Error::other)?;

						let _ = Hosted::Scan::Cache::Invalidate_Any(&File.FilePath);
					},
				}

				Totals.FilesModified += 1;
			},

			false => {},
		}
	}

	Totals.FilesProcessed = Outcome.FilesProcessed;

	Ok(Totals)
}

use std::path::Path;

use Evidential::Record::Word::Enum::RecordWord as Word;
use ::Runtime::Report;