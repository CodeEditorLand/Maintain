//! # DocumentationCore::Verb: the closed set of documentation operations
//!
//! ## What this is
//!
//! The two operations the `Documentation` command accepts, and the word each
//! one is called by on the command line and in the help text.
//!
//! ## Why it exists
//!
//! `Render` writes the trees and `Verify` reads them, and the two answer
//! different questions: whether the build succeeded, and whether what is on
//! disk was produced by the toolchain the tree pins. Naming them as variants
//! means the help text is the set rather than a list kept beside it.
//!
//! ## What it refuses
//!
//! - A free-form name: the parser accepts only these variants.
//! - A second list: `Run` matches this enum exhaustively.
//! - Behaviour: an operation names what to do, never how.

/// One documentation operation the `Documentation` verb dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum DocumentationVerb {

	/// Build the rustdoc tree of every Element and the aggregate.
	#[value(name = "Render")]
	Render,

	/// Report whether every tree was built by the active rustdoc.
	#[value(name = "Verify")]
	Verify,
}

use clap::ValueEnum;
