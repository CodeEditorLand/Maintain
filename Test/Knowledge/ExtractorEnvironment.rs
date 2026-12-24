//! # LibraryMaintain::Test::Knowledge::ExtractorEnvironment: the Derive extractors read pinned source
//!
//! ## Contract
//!
//! - Each test reads a real pinned module (under
//!   `Dependency/Microsoft/Dependency/Editor/src` or a Land Rust table) and
//!   asserts a known row the Derive extractor must produce: `Command`,
//!   `Registration`, `Diff`, `Runtime`, `Track`, `Handler` and
//!   `Channel::Call`/`Closure`.
//! - Where a `//! Limits` entry names a form the extractor does not read and
//!   that form exists in the pinned source, the test asserts the rows that ARE
//!   found and records the missed form in an ignored test whose comment names
//!   the limit, so the blind spot stays visible instead of silently partial.
//! - Synthetic fixtures pin the output rows and receipt counts each extractor
//!   produces, including the documented omissions; real pinned sources assert
//!   extracted rows and invariants rather than raw source counts.
//!
//! ## Limits
//!
//! - Asserts representative rows, not every row of each table.
//! - Ignored tests document current blind spots; they fail if run until the
//!   extractor handles the named form.
//!
//! Because: a fixture written against a remembered shape passes while the real
//! file yields partial data; reading the pinned source makes a blind spot fail
//! a test instead of producing a silently partial fact set.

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

#[path = "ExtractorEnvironment/Command.rs"]
pub mod Command;

#[path = "ExtractorEnvironment/Extractor.rs"]
pub mod Extractor;

#[path = "ExtractorEnvironment/Provider.rs"]
pub mod Provider;

#[path = "ExtractorEnvironment/Registration.rs"]
pub mod Registration;

#[path = "ExtractorEnvironment/Runtime.rs"]
pub mod Runtime;

#[path = "ExtractorEnvironment/Support.rs"]
pub mod Support;
