//! # Test::Gate::Generation::BroadReadCache: complete-input outcome cache for broad-read Gate checks
//!
//! ## Contract
//!
//! - `CompleteInputsDigestTracksFilesDirectoriesGlobsAndStampCache`: the shared
//!   `Gate::Complete_Inputs` digest changes when a file, directory or glob
//!   input is created or edited and is stable across unchanged stamp-cached
//!   reads.
//! - `MUST` use TestSupport scratch roots, serialization and environment
//!   guards; no local guard duplicates.
//!
//! ## Limits
//!
//! - Exercises the complete-input digest and outcome cache helpers on scratch
//!   roots; it does not run the full live-tree Gate.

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

use std::path::Path;

use Hosted::Stage::{Cache_Status, Why_Rebuilt};
use LibraryMaintain::Gate::{Checks, Generation::At::Outcome_Cache};


#[test]
fn CompleteInputsDigestTracksFilesDirectoriesGlobsAndStampCache() {
	let _Serial = TestSupport::Serial::Fn();

	let Root = TestSupport::Scratch::Dir::Fn("land-gate-broad-cache", "digest");

	let Entries =
		["Element/Test/File.ts", "Element/Test/Directory", "Element/Test/*.ts"];

	let Missing =
		LibraryMaintain::Gate::Complete_Inputs::Digest(&Root, &Entries);

	TestSupport::Scratch::Write::Fn(&Root, "Element/Test/File.ts", "a");

	let Created =
		LibraryMaintain::Gate::Complete_Inputs::Digest(&Root, &Entries);

	assert_ne!(Missing, Created, "creating a file must change the digest");

	let Stable =
		LibraryMaintain::Gate::Complete_Inputs::Digest(&Root, &Entries);

	assert_eq!(Created, Stable, "unchanged inputs keep the digest");

	TestSupport::Scratch::Write::Fn(&Root, "Element/Test/File.ts", "b");

	let Edited =
		LibraryMaintain::Gate::Complete_Inputs::Digest(&Root, &Entries);

	assert_ne!(Created, Edited, "editing a file must change the digest");

	TestSupport::Scratch::Write::Fn(
		&Root,
		"Element/Test/Directory/Nested.ts",
		"c",
	);

	let Directory =
		LibraryMaintain::Gate::Complete_Inputs::Digest(&Root, &Entries);

	assert_ne!(
		Edited, Directory,
		"adding a directory file must change the digest"
	);

	TestSupport::Scratch::Write::Fn(&Root, "Element/Test/Other.ts", "d");

	let Glob = LibraryMaintain::Gate::Complete_Inputs::Digest(&Root, &Entries);

	assert_ne!(Directory, Glob, "adding a glob match must change the digest");

	let _ = std::fs::remove_dir_all(&Root);
}
