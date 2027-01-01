//! # LibraryMaintain::Test::Identity::Derivation: the vectors another language must agree with
//!
//! ## Contract
//!
//! - `Canonical::Fn::Fn(Profile::IdentityProfile::Declared, <Case>)`: equals the canonical
//!   bytes recorded in `Fixture/Cases.json` for every case.
//! - `Fingerprint::Fn(<Case>)`: equals the recorded build key, is 64 lower-case
//!   hexadecimal characters, and is distinct per case.
//! - `MUST` move the key for every field and for coverage kind.
//! - `Render::Fn(<Projection>, <Record>, <Build>)`: produces the version,
//!   minimal, qualified, filesystem and JSON projections with the full key
//!   intact.
//!
//! ## Limits
//!
//! - Covers the schema-1 `Declared` contract only; schema-2 vectors under both
//!   profiles live in `Identity/Contract.rs`.
//! - Never writes the vector file, so it does not regenerate expectations.
//!
//! Test harness: the test functions share the `Cases`, `Address`, `Complete`
//! and `Record` fixtures and the vector structs.
//!
//! Because: the vectors were produced independently and a digest over a
//! hand-assembled string drifts silently; string equality has no margin.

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

#[path = "Derivation/Cases.rs"]
pub mod Cases;

#[path = "Derivation/Support.rs"]
pub mod Support;
