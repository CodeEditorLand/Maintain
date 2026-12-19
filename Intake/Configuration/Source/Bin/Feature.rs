//! # Feature bin: resolve a mechanism request into a Cargo feature list
//!
//! ## What this is
//!
//! The command-line face of `Intake::Feature`. It runs before Cargo,
//! because it is the only moment at which the feature selection can still
//! change what Cargo compiles.
//!
//! ## Why it exists
//!
//! An Element's `build.rs` cannot choose Maintain's features: by the time it
//! runs, Maintain is already built. So the choice is made here, by a tool with
//! no dependencies, and pasted into the Element's manifest or passed to Cargo.
//!
//! This is the feature-gate Console: ask it what a request costs, and it
//! answers with the exact closure rather than the whole of Maintain.
//!
//! ## What it refuses
//!
//! - An unknown mechanism, an empty request or an unusable graph: the reason is
//!   printed to stderr and the exit status is 1, so a caller that pipes the
//!   answer into a manifest cannot quietly write nothing.
//! - An unknown subcommand: the usage is printed and the status is 1.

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
