//! # CLI::Eliminate: the eliminate command's argument set
//!
//! ## What this is
//!
//! Every argument the AST inliner accepts: the file or tree to walk, the
//! glob that selects files, the size ceiling, and the four switches that
//! decide how much of the file is rewritten.
//!
//! ## Why it exists
//!
//! The parser is one struct, so the inliner's options are parsed in one place
//! and the transform pipeline is handed a resolved value instead of the
//! command line.
//!
//! ## What it refuses
//!
//! - A lowercase flag: every long name is PascalCase.
//! - A second default site: the glob and the size ceiling come from
//!   `Eliminate::Fallback`, which the pipeline reads too.
//! - A write before the plan: the dry-run flag is parsed here and honoured by
//!   the caller.

use clap::Parser;

use crate::Eliminate::Fallback::{Glob, Size};

/// The argument set of one inlining pass.
#[derive(Parser, Debug, Clone)]
#[command(
	name = "Eliminate",
	about = concat!(
		"Inline single-use Rust let-bindings ",
		"(non-mutated, non-closure-captured)"
	)
)]
pub struct Struct {
	/// The file or directory to process.
	#[arg(long = "Path", short = 'p', default_value = ".")]
	pub Path:std::path::PathBuf,

	/// The glob, relative to `Path`, that selects the files to read.
	#[arg(long = "Glob", short = 'g', default_value = Glob::Const)]
	pub Glob:String,

	/// Preview the changes and write no file.
	#[arg(long = "DryRun", short = 'd')]
	pub DryRun:bool,

	/// The largest AST node count an initialiser may have and still inline.
	#[arg(long = "MaxSize", default_value_t = Size::Const)]
	pub MaxSize:usize,

	/// Also inline bindings that carry leading doc comments or attributes.
	#[arg(long = "InlineComments")]
	pub InlineComments:bool,

	/// Print a line for every binding that is inlined.
	#[arg(long = "Verbose", short = 'v')]
	pub Verbose:bool,

	/// Reformat the whole file after inlining instead of only the sites.
	#[arg(long = "Reformat", short = 'r')]
	pub Reformat:bool,

	/// Only inline pure initialisers (no calls, methods, macros or blocks).
	#[arg(long = "Strict")]
	pub Strict:bool,
}
