//! # CLI::Eliminate: the eliminate command's argument set
//!
//! ## Contract
//!
//! - `Schema index`: declares the clap argument set `Struct` and Maintain's
//!   filesystem layer `Format`, `Process`, `Run` and `Stats`; the text
//!   transform lives in the `Eliminate` crate.
//! - `Struct`: the clap argument set for one inlining pass: `Path`, `Glob`,
//!   `DryRun`, `MaxSize`, `InlineComments`, `Verbose` and `Reformat`.
//! - `MUST` every long flag be PascalCase and the `Glob`/`MaxSize` defaults
//!   come from `Eliminate::Fallback`.
//! - Refuses a lowercase flag spelling when clap parses the command line
//!   (mechanism: explicit `#[arg(long = "...")]` names).
//!
//! ## Limits
//!
//! - Does not honour `DryRun`; the caller reads the flag and the pass writes
//!   only when it is false.
//! - Does not validate `Glob` or `MaxSize`; the transform pipeline consumes
//!   them as given.
//! - Nothing at this level: declaration file; `Run` owns the pass.
//!
//! Because: clap derives a parser from one struct, so the pipeline receives
//! resolved values instead of the command line.

pub mod Format;

pub mod Process;

pub mod Run;

pub mod Stats;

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
	#[arg(long = "Path", short = 'p', default_value = ".", alias = "path")]
	pub Path:std::path::PathBuf,

	/// The glob, relative to `Path`, that selects the files to read.
	#[arg(long = "Glob", short = 'g', default_value = Glob::Const, alias = "glob")]
	pub Glob:String,

	/// Preview the changes and write no file.
	#[arg(long = "DryRun", short = 'd', aliases = ["dryrun", "dry-run"])]
	pub DryRun:bool,

	/// The largest AST node count an initialiser may have and still inline.
	#[arg(long = "MaxSize", default_value_t = Size::Const, aliases = ["maxsize", "max-size"])]
	pub MaxSize:usize,

	/// Also inline bindings that carry leading doc comments or attributes.
	#[arg(long = "InlineComments", aliases = ["inlinecomments", "inline-comments"])]
	pub InlineComments:bool,

	/// Print a line for every binding that is inlined.
	#[arg(long = "Verbose", short = 'v', alias = "verbose")]
	pub Verbose:bool,

	/// Reformat the whole file after inlining instead of only the sites.
	#[arg(long = "Reformat", short = 'r', alias = "reformat")]
	pub Reformat:bool,
}

use clap::Parser;
use Eliminate::Fallback::{Glob, Size};
