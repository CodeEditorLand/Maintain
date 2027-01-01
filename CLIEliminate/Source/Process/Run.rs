//! # CLIEliminate::Process::Run: walk the tree and rewrite it
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, Pattern:&str, Options:&Options::Struct) ->
//!   Result::Type<Stats::CLIEliminateStatsRow>`: compile the matcher, collect the selected
//!   files, run `File::Fn::Fn` on each over `Runtime::Pool::Ordered::Each::Fn`,
//!   print the per-file `--Verbose` lines and dry-run previews in discovery
//!   order, and return the summed totals.
//! - `MUST` process every collected path and count it once (mechanism: `zip` of
//!   `Files` with the pool results).
//! - `MUST` report the first failure in discovery order (mechanism:
//!   `Pool::Ordered::Each::Fn`).
//! - `MUST NOT` let a worker print; this module owns the output order
//!   (mechanism: `File::Fn::Fn` prints nothing).
//! - Refuses an invalid pattern and any per-file failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Runs every collected file before reporting a failure; a failed run may
//!   already have rewritten earlier files in the tree.
//! - Does not stop on the first failure; the pool collects every result and
//!   returns the first error in input order.
//!
//! Because: every selected file is its own document, so the pass runs on the
//! pool and this module prints in discovery order.

/// Discover the files the pattern selects and rewrite each one.
///
/// # Errors
///
/// Returns `Err` when the pattern does not compile or any file's pass fails;
/// the first failure in discovery order is returned after every file has run.
pub fn Fn(
	Root:&Path,

	Pattern:&str,

	Options:&crate::CLIEliminateCLIEliminate,
) -> ::Generator::Runtime::Error::Result::ErrorResultType<
	crate::Stats::CLIEliminateStatsRow,

> {

	let Matcher = super::Glob::Fn(Pattern)?;

	let Files = super::Collect::Fn::Fn(Root, &Matcher);

	let Done = ::Runtime::Pool::Ordered::Each::Fn(
		&Files,

		|FilePath:&std::path::PathBuf| super::File::Fn::Fn(FilePath, Options),
	)?;

	let mut Totals = crate::Stats::CLIEliminateStatsRow::default();

	for (FilePath, Each) in Files.iter().zip(Done) {
		// `Pool::Ordered::Each::Fn` already unwrapped the per-file results: it
		// returns the first failure in discovery order and the values
		// otherwise.
		let (One, Preview) = Each;

		match Options.Verbose && One.FilesModified > 0 {
			true => {
				let Count =
					format!("{} binding(s) inlined", One.BindingsInlined);

				Report::Detail::Fn(
					Word::Changed,

					&[&FilePath.display().to_string(), &Count],
				);
			},

			false => {},
		}

		// The preview is a file's whole text, not a record: it is printed as
		// the block it is, once, in the order the plan collected the files.
		match Preview {
			Some(Text) => {
				println!(
					"--- {} (dry-run, not written) ---\n{}",

					FilePath.display(),

					Text
				);
			},

			None => {},
		}

		Totals.FilesProcessed += 1;

		Totals.FilesModified += One.FilesModified;

		Totals.BindingsInlined += One.BindingsInlined;
	}

	Ok(Totals)
}

use std::path::Path;

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Runtime::Report;
