//! # LibraryMaintain::Test::Knowledge::SampledExtractorContract: procedurally sampled extractor contract
//!
//! ## Contract
//!
//! - The sample set is derived procedurally from the pinned VS Code source:
//!   every product `.ts`/`.tsx` file under
//!   `Dependency/Microsoft/Dependency/Editor/src` that mentions a construct,
//!   stratified by construct kind (`registerCommand`, `services.set` /
//!   `registerSingleton`), sorted by relative path and sampled every `len /
//!   5`-th file (deterministic).
//! - Expected values stay independent of the extractor: a simple lexical reader
//!   (first quoted literal after the callee) supplies the expected command ids
//!   and every recognized command id appears in the sampled file text.
//! - Extractor invariants hold: `Receipt.Candidate == Recognized +
//!   Unsupported`, `Recognized` equals the records `Fn` produced, and every
//!   recognized binding is counted as a candidate.
//! - Reports per-kind coverage (sites or candidates vs recognized vs
//!   unsupported) and writes the manifest to `Target/ExtractorSample.json`.
//! - Synthetic fixtures pin the exact rows and receipt counts each extractor
//!   produces: string-literal commands and aliases are read in source order,
//!   top-level and function-body bindings are recognized, and an `if`-block
//!   binding or unreadable argument is omitted from the records.
//!
//! ## Limits
//!
//! - The simple reader is a lexical scan, not a parser: it does not resolve
//!   identifiers, member expressions or template literals.
//! - Covers the two TS-reading extractor families (`Command`, `Registration`);
//!   other extractors keep their pinned-source tests in `ExtractorEnvironment`.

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

#[path = "SampledExtractorContract/Command.rs"]
pub mod Command;

#[path = "SampledExtractorContract/Registration.rs"]
pub mod Registration;

#[path = "SampledExtractorContract/Support.rs"]
pub mod Support;
