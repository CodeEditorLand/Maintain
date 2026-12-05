
//! # Eliminate::Process::Run: walk the tree and rewrite it
//!
//! ## What this is
//!
//! One run: build the matcher, collect the selected files, transform each
//! one, and accumulate the totals.
//!
//! ## Why it exists
//!
//! A file that fails stops the run rather than leaving the tree half
//! rewritten, so the loop cannot be a `try_for_each` over the transform: the
//! counter is mutable state and `?` has to leave the frame with it intact.
//!
//! ## What it refuses
//!
//! - A parallel walk: files are rewritten in discovery order.
//! - A skipped file: every collected path is processed and counted.
//! - A swallowed error: the first failure propagates.

use std::path::Path;

/// Discover the files the pattern selects and rewrite each one.
pub fn Fn(
	Root:&Path,

	Pattern:&str,

	Options:&crate::Eliminate::Options::Struct,
) -> crate::Eliminate::Result::Type<crate::Eliminate::Stats::Struct> {
	let mut Totals = crate::Eliminate::Stats::Struct::default();

	let Matcher = super::Glob::Fn(Pattern)?;

	let Files = super::Collect::Fn(Root, &Matcher);

	for FilePath in Files {
		Totals.FilesProcessed += 1;

		super::File::Fn(&FilePath, Options, &mut Totals)?;
	}

	Ok(Totals)
}
