//! # Identity::Error: the four ways a capture can fail
//!
//! ## What this is
//!
//! The context's own failure type: a repository that will not open, a file that
//! will not read, a program that will not run, and a refusal. Each carries the
//! one sentence that names what could not be established.
//!
//! ## Why it exists
//!
//! This context is compiled twice - once into the library and once into the
//! build script, which shares these files by `#[path]` - and the build script
//! has no `crate::Runtime`. An error type the kernel owns is what lets one body
//! of code serve both, and it is the same separation a shared identity crate
//! will need when the kernel is extracted.
//!
//! ## What it refuses
//!
//! - A silent fallback: a capture that cannot establish a fact returns here,
//!   and the caller records the domain as `Unresolved` rather than guessing a
//!   value.
//! - A wrapped foreign error: `git2` and `std` errors are flattened to their
//!   message, because the caller reports a reason and never inspects a cause.
//! - A fifth variant: four kinds of failure cover the capture, and a synonym
//!   would let two spellings mean one thing.

/// A capture failure, with the reason the caller reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
	/// A repository could not be opened, read or resolved.
	Git(String),

	/// A file could not be read, written or found.
	IO(String),

	/// A program the capture depends on could not be run.
	Command(String),

	/// The capture will not state a fact it cannot establish.
	Refused(String),
}

pub mod Result;
