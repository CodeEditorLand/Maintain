//! # Eliminate::Options: the knobs of one inlining pass
//!
//! ## What this is
//!
//! Where to look, what to select, how large an initialiser may be, and the
//! four switches that decide how much of a file is rewritten.
//!
//! ## Why it exists
//!
//! The transform reads no command line: it receives this value, so one
//! resolution decides the whole pass and the pipeline stays a pure function
//! of its input.
//!
//! ## What it refuses
//!
//! - A second default site: `Default` and `Fallback` state each value once.
//! - A lowercase field: every name is PascalCase.
//! - A guessed target: the path and the glob are stated by the caller.

use std::path::PathBuf;

use crate::Eliminate::Fallback::{Glob, Size};

/// The resolved arguments of one inlining pass.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The file or directory to process.
	pub Path:PathBuf,

	/// The glob, relative to `Path`, that selects the files to read.
	pub Glob:String,

	/// The largest AST node count an initialiser may have and still inline.
	pub MaxSize:usize,

	/// When `true`, bindings that carry leading doc comments or attributes
	/// are still eligible for inlining.
	pub InlineComments:bool,

	/// When `true`, show what would change without writing any file.
	pub DryRun:bool,

	/// When `true`, print a line for every binding that is inlined.
	pub Verbose:bool,

	/// When `true`, reformat the whole file after inlining instead of
	/// rewriting only the inlined sites.
	pub Reformat:bool,

	/// When `true`, only pure initialisers (literals, paths, fields,
	/// operators, constructors) are inlined: no call, method, macro or
	/// block, so no temporary can outlive its statement.
	pub Strict:bool,
}

impl Struct {
	/// The options an inlining pass starts from.
	///
	/// An inherent constructor rather than a `Default` impl: the trait
	/// method spelling is lowercase and every identifier here is PascalCase.
	pub fn Default() -> Self {
		Self {
			Path:PathBuf::from("."),

			Glob:Glob::Const.to_string(),

			MaxSize:Size::Const,

			InlineComments:false,

			DryRun:false,

			Verbose:false,

			Reformat:false,

			Strict:false,
		}
	}
}
