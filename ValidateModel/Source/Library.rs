//! # ValidateModel: the shared validator report, options, repository and parser leaf
//!
//! ## Contract
//!
//! - Holds the pure shared modules every static validator and Maintain context
//!   reads without compiling the Validate framework: `Report` (the report and
//!   severity model), `Options` (the flag bag), `Repository` (read-only
//!   repository helpers) and `Parse` (the parser-backed extractors).
//! - `MUST NOT` depend on `Maintain`, the `Validate` framework or any other
//!   Maintain context; consumers reach the modules through the external crate
//!   path `::ValidateModel::<Module>` with no re-export facade.
//! - `MUST` keep the shared parsers: `syn` for Rust, `toml`, `serde_json` and
//!   the shared OXC `Syntactic::TypeScript::Parse::File` boundary.
//!
//! ## Limits
//!
//! - Pure shared modules only; the validator harness, registry, selection,
//!   incremental cache, certificate verification and gates stay in Maintain's
//!   `Validate` context.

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

pub mod Options;

pub mod Parse;

pub mod Report;

pub mod Repository;
