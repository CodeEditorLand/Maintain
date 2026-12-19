//! # Maintain: the binary entry point
//!
//! ## Contract
//!
//! - `main()`: parse the PascalCase verb surface with
//!   `CLI::Root::Struct::parse` and dispatch through `CLI::Run::Fn`.
//! - `MUST` print a dispatch error to standard error and exit non-zero.
//! - `MUST NOT` keep a second verb table, mode detection or dispatcher.
//!
//! ## Limits
//!
//! - Nothing beyond process setup: verb parsing and dispatch live in
//!   `CLI::Run::Fn`.
//!
//! Because: argument parsing and dispatch stay beside the verbs they name.
//!
//! Crate root: `Main` declares the binary entry point and its allocator.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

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
