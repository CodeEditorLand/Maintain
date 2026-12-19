//! # Feature bin: resolve a mechanism request into a Cargo feature list
//!
//! ## Contract
//!
//! - `main()`: dispatch `known`, `line <mechanism>...` and `manifest <path>
//!   <mechanism>...` to `Intake::Feature`, print the answer to stdout and exit
//!   0, or print the cause to stderr and exit 1.
//! - `MUST` print `Feature::Known()` lines for `known` and exit 0 (mechanism:
//!   `match` on the first argument).
//! - Refuses an unknown subcommand or a missing `manifest` path by printing
//!   usage to stderr and exiting 1 (mechanism: `Usage(); 1` arms).
//! - Refuses a failed answer from `Feature::Line` or `Feature::Manifest` by
//!   printing the cause to stderr and exiting 1 (mechanism: `Report` matches
//!   `Result`).
//!
//! ## Limits
//!
//! - Has no dependencies; does not write a manifest or change an
//!   already-started Cargo build.
//! - Does not accept a mechanism list before `manifest`'s path argument.
//!
//! Implementation detail: `Rest`, `Report` and `Usage` are used by `main`
//! alone.

// House style: identifiers are PascalCase, so the case lints are off here too.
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

use Intake::Feature;

/// Entry point: dispatch the subcommand and exit with its status.
fn main() {
	let Arguments:Vec<String> = std::env::args().skip(1).collect();

	let Status = match Arguments.first().map(|Each| Each.as_str()) {
		Some("known") => {
			for Each in Feature::Known() {
				println!("{}", Each);
			}

			0
		},

		Some("line") => Report(Feature::Line(&Rest(&Arguments))),

		Some("manifest") => {
			match Rest(&Arguments).split_first() {
				Some((Path, Required)) => {
					Report(Feature::Manifest(Required, Path))
				},

				None => {
					Usage();

					1
				},
			}
		},

		_ => {
			Usage();

			1
		},
	};

	std::process::exit(Status);
}

/// Everything after the subcommand.
fn Rest(Arguments:&[String]) -> Vec<&str> {
	Arguments.iter().skip(1).map(|Each| Each.as_str()).collect()
}

/// Print an answer, or the reason there is none.
fn Report(Answer:Result<String, String>) -> i32 {
	match Answer {
		Ok(It) => {
			println!("{}", It);

			0
		},

		Err(Cause) => {
			eprintln!("{}", Cause);

			1
		},
	}
}

/// The command surface.
fn Usage() {
	eprintln!(
		"usage:\n  Feature known                      list every mechanism\n  \
		 Feature line <mechanism>...        the feature list to pass to \
		 Cargo\n  Feature manifest <path> <mechanism>...  the \
		 build-dependencies line\n\nMechanisms are resolved transitively: \
		 `Oracle` implies `Identity`."
	);
}
