//! # Eliminate::Error: every way an inlining pass fails
//!
//! ## What this is
//!
//! A closed enum of the three failures a pass can produce: the disk, a file
//! that does not parse, and a glob that does not compile.
//!
//! ## Why it exists
//!
//! The transform walks a tree and writes files back, so a failure has to say
//! which file and which stage stopped it. One enum keeps the list closed and
//! lets `?` convert each library error once.
//!
//! ## What it refuses
//!
//! - A string error: every variant names the layer that failed.
//! - A swallowed cause: each conversion keeps the source error.
//! - A panic as control flow: a failure is a value.

use thiserror::Error;

/// Every way an inlining pass can fail.
#[derive(Error, Debug)]
pub enum Enum {
	/// An operating-system error.
	#[error("IO error: {0}")]
	IO(#[from] std::io::Error),

	/// A source file did not parse.
	#[error("Parse error in {Path}: {Source}")]
	Parse { Path:String, Source:syn::Error },

	/// A script file did not parse, or carries no supported extension.
	#[error("Parse error in {Path}: {Source}")]
	Script { Path:String, Source:String },

	/// A glob pattern did not compile.
	///
	/// Two tokens because the failure is the pattern, not the glob library;
	/// no single word carries both.
	#[error("Glob pattern error: {0}")]
	GlobPattern(#[from] globset::Error),
}
