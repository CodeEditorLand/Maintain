//! # LibraryMaintain::Test::Identity::Contract: the types refuse what the vectors cannot show
//!
//! ## Contract
//!
//! - `Digest::IdentityDigest::Parse(<Text>)`: accepts exactly 64 lower-case hexadecimal
//!   characters and refuses every other shape; serde decoding enforces the same
//!   boundary.
//! - `Coverage::Enum`: refuses `Complete` or `Partial` without a valid digest
//!   and `Unresolved` or `NotApplicable` with one (mechanism: serde
//!   deserialisation), and serialises as `{ Digest, Coverage }`.
//! - `Schema::Type::Fn(<N>)`: accepts 1 and 2 and refuses 0 and 3; serde
//!   matches.
//! - `Domain::Name::Fn`: v1 names `Land.Identity.Build.v1`; v2 names
//!   `Land.Identity.Build.v2.Declared` or `.Sorted`.
//! - `Fingerprint::Fn(<Record>)`: equals the `Declared` profile key and differs
//!   from the `Sorted` key.
//! - `MUST` replay all 8 schema-2 vector cases and the 3 recorded sorted
//!   vectors exactly.
//!
//! ## Limits
//!
//! - Does not write or regenerate either vector file; the recorded digests are
//!   the expectation.
//! - Proves the type and decoding contract for the cases listed, not every
//!   invalid record shape.
//!
//! Test harness: the test functions share the `Vectors`, `Complete` and
//! `Record` fixtures and the vector structs.
//!
//! Because: an invalid record must be unconstructible at the type and decoding
//! boundary, not merely absent from valid vectors.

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

#[path = "Contract/Cases.rs"]
pub mod Cases;

#[path = "Contract/Support.rs"]
pub mod Support;
