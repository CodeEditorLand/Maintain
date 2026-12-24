//! # LibraryMaintain::Test::Report: dev telemetry capture drains back
//!
//! ## Contract
//!
//! - `Report::Capture(<Word>, <Fields>)`: queues a telemetry record with the
//!   given word and fields.
//! - `Report::Drained() -> Vec<...>`: returns the queued records; after an
//!   initial drain, a captured `Note` with field `["one"]` is returned intact.
//!
//! ## Limits
//!
//! - Asserts one record and one drain; it does not test multiple queued
//!   records, concurrent capture, or that a second drain is empty.
//! - Nothing at this level: an assertion failure fails the test.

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

use LibraryMaintain::Runtime::Report;
use Evidential::Record::Word::Enum::Enum as Word;

/// Assert a captured `Note` record drains back with its word and one field
/// intact.
#[test]
fn Report_Capture_Drains() {
	let _ = Report::Drained::Fn();

	Report::Capture::Fn(Word::Note, &["one"]);

	let Drained = Report::Drained::Fn();

	assert_eq!(Drained.len(), 1);

	assert_eq!(Drained[0].Word, Word::Note);

	assert_eq!(Drained[0].Field, vec!["one".to_string()]);
}
