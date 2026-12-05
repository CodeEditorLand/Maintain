
//! # Eliminate::Process::Glob: the compiled file matcher
//!
//! ## What this is
//!
//! One glob string compiled into a `GlobSet` the walk tests every candidate
//! path against.
//!
//! ## Why it exists
//!
//! Compiling the pattern once per run is what keeps the walk from parsing it
//! per file, and a bad pattern is reported before any file is read.
//!
//! ## What it refuses
//!
//! - A per-file compile: the matcher is built once.
//! - A swallowed pattern error: the glob library's error is carried out.

use globset::{GlobSet, GlobSetBuilder};

/// Compile one pattern into a matcher.
pub(super) fn Fn(Pattern:&str) -> crate::Eliminate::Result::Type<GlobSet> {
	let mut Builder = GlobSetBuilder::new();

	Builder.add(globset::Glob::new(Pattern)?);

	Ok(Builder.build()?)
}
