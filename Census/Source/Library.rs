//! # Census: counts over the Land Rust tree
//!
//! ## Contract
//!
//! - `Fn::Fn(Root:&Path) -> Result<Report::CensusReportRow, String>`: walk `Root` and
//!   count Rust files, lines, tests, panic-prone tokens, raw capability
//!   attributes and Element assembly declarations.
//! - `By_Crate::Fn(Root:&Path) -> Result<Vec<(String, Report::CensusReportRow)>,
//!   String>`: run `Fn::Fn` on each crate directory below `Element/*` and
//!   `Substrate/*`.
//! - `MUST` skip `Target`, `node_modules` and `.git` directories (mechanism:
//!   `matches!` guard in the walk).
//! - Refuses a missing root or an unreadable directory (mechanism: `Guard` and
//!   `Result` from `fs::read_dir`).
//! - Skips an unreadable entry or file rather than counting it as empty
//!   (mechanism: `Take_Ok_Or(..., continue)`).
//!
//! ## Limits
//!
//! - Does not parse Rust: every count is a textual match, so tokens inside
//!   comments and strings are counted too.
//! - Does not follow a fixed crate list; only directories holding a
//!   `Cargo.toml` under `Element` or `Substrate` are reported.
//! - Does not write anything.
//!
//! Because: centralisation claims are numbers, and one function produces the
//! before-and-after counts reproducibly.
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

pub mod By_Crate;

pub mod Fn;

pub mod Report;

pub mod Walk;
