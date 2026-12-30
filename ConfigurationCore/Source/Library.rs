//! # ConfigurationCore: the pure configuration schema sections of land-config.json
//!
//! ## Contract
//!
//! - Holds the schema-only configuration sections shared by Maintain's
//!   `Configuration` root: `Binary`, `CLI`, `Environment`, `Feature`,
//!   `Output::Format`, `Parse` and `Template`.
//! - `MUST` pin every serde key with an explicit `#[serde(rename = "...")]`
//!   (mechanism: per-field attributes).
//! - `MUST NOT` depend on `Maintain`; consumers reach the sections through the
//!   external crate path `::ConfigurationCore::<Module>`.
//!
//! ## Limits
//!
//! - Schema and value-parser primitives only; Maintain's `Configuration` keeps
//!   the `Struct` root and the `Build`, `Load`, `Profile` and `Workbench`
//!   relations.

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

pub mod Binary;

pub mod CLI;

pub mod Environment;

pub mod Feature;

pub mod Output;

pub mod Parse;

pub mod Template;
