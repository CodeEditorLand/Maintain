//! # LibraryMaintain::Test::Oracle: tests for `Rest::Oracle`
//!
//! ## Contract
//!
//! - `Oracle::Fn(<Text>, <Path>, <Revision>)`: reports schema
//!   `Maintain.Oracle/2`, status `ObservedSyntaxPlusSameFileHeritage`, language
//!   `typescript`, source SHA-256, the fixture's top-level declaration kinds
//!   (interface, class, enum, type alias, variable), members, parameters,
//!   types, proxies, imports, exports and byte evidence.
//! - `MUST` mark same-file base members `Inherited`, name external heritage in
//!   `Unresolved`, and record byte offsets as UTF-8.
//! - Refuses an unparseable source, an unsupported extension, and a duplicate
//!   top-level name (mechanism: `Result` carrying the diagnostic).
//! - `Oracle::Tree(<Working>)`: walks the tree, skips failed modules, counts
//!   non-source extensions, and returns sorted paths.
//! - `Oracle::Git::Open(<Path>, <Revision>)`: requires a full 40-character
//!   commit ID and reads the pinned blob rather than the working tree.
//!
//! ## Limits
//!
//! - Fixture tests are always-on; the git-backed tests are ignored and read the
//!   pinned upstream checkout only when run explicitly.
//! - `Tree` observes whatever tree it is given, so its label is not a verified
//!   revision unless the source is git-backed.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: the test functions share the `Fixture`, `Read`, `Named` and
//! `Member` fixtures.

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

#[path = "Oracle/Config.rs"]
pub mod Config;

#[path = "Oracle/Corpus.rs"]
pub mod Corpus;

#[path = "Oracle/Declaration.rs"]
pub mod Declaration;

#[path = "Oracle/Evidence.rs"]
pub mod Evidence;

#[path = "Oracle/Git.rs"]
pub mod Git;

#[path = "Oracle/Member.rs"]
pub mod Member;

#[path = "Oracle/Module.rs"]
pub mod Module;

#[path = "Oracle/Refuse.rs"]
pub mod Refuse;

#[path = "Oracle/Support.rs"]
pub mod Support;
