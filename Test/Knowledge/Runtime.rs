//! # Derive::Runtime: the pinned runtime is not the acquired runtime
//!
//! ## What this is
//!
//! Reads SideCar's real `Cache.json` and resolves the upstream's declared Node
//! version against it.
//!
//! ## Why it exists
//!
//! This is the R23 finding as an executable check. The cache holds a newer
//! patch under the same major directory, so "Node 24 is vendored" is true while
//! "Node 24.22.3 is vendored" is false - and only a resolution can tell the two
//! apart.
//!
//! ## What it refuses
//!
//! - A fixture cache: the file read is the one the vendoring run wrote.
//! - A directory listing: majors are not versions.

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

use std::path::PathBuf;

use Maintain::Derive::Runtime::{Extract, Resolve};

/// The cache states a patch, and the pin is not it.
#[test]
fn ResolvesPinnedRuntime() {
	let Path =
		PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../SideCar/Cache.json");

	let Text = std::fs::read_to_string(&Path).expect("the cache is readable");

	let Entries =
		Extract::Fn(&Text, "Cache.json").expect("the cache is parsed");

	assert!(
		Entries.iter().any(|Each| {
			Each.Arch == "aarch64-apple-darwin" && Each.Major == 24
		}),
		"the local architecture has a v24 entry"
	);

	let Pinned = Resolve::Fn(&Entries, "24.22.3", "aarch64-apple-darwin")
		.expect("the requirement resolves");

	assert!(!Pinned.Satisfied, "a newer patch does not satisfy an exact pin");

	assert_eq!(
		Pinned.Actual.as_deref(),
		Some("24.23.0"),
		"the cache holds a different patch under the same major"
	);

	let Held = match Pinned.Actual.as_deref() {
		Some(Each) => {
			Resolve::Fn(&Entries, Each, "aarch64-apple-darwin")
				.expect("the held version resolves")
		},

		None => panic!("a v24 entry exists"),
	};

	assert!(Held.Satisfied, "the version actually held is satisfied");
}
