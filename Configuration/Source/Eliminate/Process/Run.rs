//! # Eliminate::Process::Run: walk the tree and rewrite it
//!
//! ## What this is
//!
//! One run: build the matcher, collect the selected files, transform each
//! one, and accumulate the totals.
//!
//! ## Why it exists
//!
//! Every selected file is its own document: read, parsed, rewritten and
//! written back without reading any other. That is what makes the pass
//! parallel - the files run on the pool, and the report is written here, in
//! discovery order, so what a reader sees does not depend on which worker
//! finished first.
//!
//! A failure still stops the run rather than leaving the tree half rewritten:
//! the pool returns the results in order and the first failure in that order
//! is the one reported, which is the file a sequential pass would have named.
//!
//! ## What it refuses
//!
//! - A skipped file: every collected path is processed and counted.
//! - A swallowed error: the first failure in discovery order propagates.
//! - A shared counter: a file reports what it contributed, so no worker touches
//!   another's totals.
//! - A worker that prints: the pool owns the work, this module owns the order.

use std::path::Path;

use ::Evidential::Word;

use crate::Runtime::Report;

/// Discover the files the pattern selects and rewrite each one.
pub fn Fn(
	Root:&Path,

	Pattern:&str,

	Options:&crate::Eliminate::Options::Struct,
) -> crate::Eliminate::Result::Type<crate::Eliminate::Stats::Struct> {
	let Matcher = super::Glob::Fn(Pattern)?;

	let Files = super::Collect::Fn(Root, &Matcher);

	let Done =
		crate::Runtime::Pool::Each(&Files, |FilePath:&std::path::PathBuf| {
			super::File::Fn(FilePath, Options)
		})?;

	let mut Totals = crate::Eliminate::Stats::Struct::default();

	for (FilePath, Each) in Files.iter().zip(Done) {
		// `Pool::Each` already unwrapped the per-file results: it returns the
		// first failure in discovery order and the values otherwise.
		let (One, Preview) = Each;

		match Options.Verbose && One.FilesModified > 0 {
			true => {
				let Count =
					format!("{} binding(s) inlined", One.BindingsInlined);

				Report::Detail(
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
