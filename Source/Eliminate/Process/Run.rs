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
//! parallel - the files run on the pool, and the totals are added up in
//! discovery order afterwards, so a report reads the same whichever worker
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
//! - A shared counter: a file reports what it contributed, so no worker
//!   touches another's totals.

use std::path::Path;

/// Discover the files the pattern selects and rewrite each one.
pub fn Fn(
	Root:&Path,

	Pattern:&str,

	Options:&crate::Eliminate::Options::Struct,
) -> crate::Eliminate::Result::Type<crate::Eliminate::Stats::Struct> {
	let Matcher = super::Glob::Fn(Pattern)?;

	let Files = super::Collect::Fn(Root, &Matcher);

	let Done = crate::Runtime::Pool::Each(&Files, |FilePath:&std::path::PathBuf| {
		super::File::Fn(FilePath, Options)
	})?;

	let mut Totals = crate::Eliminate::Stats::Struct::default();

	for Each in Done {
		Totals.FilesProcessed += 1;

		Totals.FilesModified += Each.FilesModified;

		Totals.BindingsInlined += Each.BindingsInlined;
	}

	Ok(Totals)
}
