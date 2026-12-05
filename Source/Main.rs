#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match,
	// House style: a decision is a `match` with named arms, never an
	// `if let`, `matches!` or `?` shortcut. These lints contradict that
	// rule, so they are off crate-wide rather than per site.
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark
)]

//! # Maintain: the binary entry point
//!
//! ## What this is
//!
//! The only executable target. It parses the PascalCase verb surface and
//! hands the chosen verb to `CLI::Run::Fn`, which is the one dispatcher.
//!
//! ## Why it exists
//!
//! Argument parsing and dispatch live beside the verbs they name, so this
//! file cannot drift from the CLI: it has no table of its own, no mode
//! detection and no second spelling of a command.
//!
//! ## What it refuses
//!
//! - A second dispatcher: every verb is matched in `CLI::Run::Fn`.
//! - A silent failure: an error is printed to standard error and the process
//!   exits non-zero.
//! - A swallowed exit code: the dispatch result decides the status.

use clap::Parser;
use Maintain::CLI;

/// The allocator every pass runs under.
///
/// The tree passes allocate one string per file and one argument vector per
/// batch, and they free them across a bounded pool of threads. mimalloc
/// keeps a per-thread free list, so a worker's allocation is not handed to
/// another thread's arena on the next file.
#[global_allocator]
static Allocator:mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
	let Parsed = CLI::Root::Struct::parse();

	match CLI::Run::Fn(Parsed.Verb) {
		Ok(()) => {},

		Err(Cause) => {
			eprintln!("Error: {}", Cause);

			std::process::exit(1);
		},
	}
}
