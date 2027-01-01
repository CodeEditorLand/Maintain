//! # Verify: compare what a derivation produced with what it produced before
//!
//! ## Contract
//!
//! - `Fn::Fn(A, B) -> Result<Replay::Report::ReplayReportRow, Fault::VerifyFaultEnum>`: compare two
//!   trees through `Replay::Fn`.
//! - `Fault::VerifyFaultEnum`: the two ways a comparison fails: `Missing(String)` for an
//!   absent root and `Read(String)` for a failed read.
//! - `MUST` compare bytes directly, not digests (mechanism: `One == Two` on
//!   `fs::read` bytes; digests are computed only to name a divergence).
//! - `MUST` refuse an absent root as `Fault::VerifyFaultEnum::Missing` (mechanism:
//!   `Guard(Root.is_dir(), ...)`).
//! - `MUST` normalise relative paths to `/` (mechanism:
//!   `Hosted::Path::Relative_Or`).
//! - `MUST` record at most `Replay::Cap::Const` divergences and set `Truncated`
//!   when more exist (mechanism: `Divergences.len() == Cap` breaks the loop).
//! - Refuses a read failure as `Fault::VerifyFaultEnum::Read` (mechanism: `map_err` on
//!   `read_dir` and its entries).
//!
//! ## Limits
//!
//! - Does not compare metadata, permissions or timestamps, only relative paths
//!   and bytes.
//! - Does not guarantee a complete divergence list past `Replay::Cap::Const`.
//! - Does not write anything.
//!
//! Because: a replay that only counts files or compares sizes passes for the
//! wrong reasons; direct comparison cannot.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

#[macro_use]
pub mod Lexeme;

pub mod Fault;

pub mod Fn;

pub mod Replay;
