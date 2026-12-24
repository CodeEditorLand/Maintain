//! # LibraryMaintain::Test::Knowledge::Runtime: the pinned runtime is not the acquired runtime
//!
//! ## Contract
//!
//! - `Extract::Fn(<Text>, "Cache.json")`: finds an `aarch64-apple-darwin` entry
//!   for major 24.
//! - `Resolve::Fn(<Entries>, "24.22.3", "aarch64-apple-darwin")`: reports not
//!   satisfied with actual `24.24.0`; resolving `24.24.0` is satisfied.
//!
//! ## Limits
//!
//! - Reads the pinned SideCar cache only; asserts one architecture and one
//!   major version.
//!
//! Because: the cache holds a newer patch under the same major, and only a
//! resolution distinguishes "Node 24" from "Node 24.22.3".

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
		Some("24.24.0"),
		"the cache holds a different patch under the same major"
	);

	assert!(
		(match Pinned.Actual.as_deref() {
			Some(Each) => {
				Resolve::Fn(&Entries, Each, "aarch64-apple-darwin")
					.expect("the held version resolves")
			},

			None => panic!("a v24 entry exists"),
		})
		.Satisfied,
		"the version actually held is satisfied"
	);
}

use std::path::PathBuf;

use LibraryMaintain::Derive::Runtime::{Extract, Resolve};
