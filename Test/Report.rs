//! # Maintain::Test::Report
//!
//! ## What this is
//!
//! Tests for `Runtime::Report`'s dev telemetry capture: a record captured
//! through `Report::Capture` is drained back once by `Report::Drained`, with
//! its word and fields intact (`Report_Capture_Drains`).
//!
//! ## What it refuses
//!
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

use Maintain::Runtime::Report;
use ::Evidential::Word;

#[test]
fn Report_Capture_Drains() {
	let _ = Report::Drained();

	Report::Capture(Word::Note, &["one"]);

	let Drained = Report::Drained();

	assert_eq!(Drained.len(), 1);

	assert_eq!(Drained[0].Word, Word::Note);

	assert_eq!(Drained[0].Field, vec!["one".to_string()]);
}
