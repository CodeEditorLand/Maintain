//! # AssetTables: typed static asset MIME and shipped-theme tables and their canonical inputs
//!
//! ## Contract
//!
//! - Declares `Model` (typed MIME rows — extension, full media type, bare type
//!   and the `Cacheable`/`AssetRequest` policy flags — plus typed built-in
//!   theme contribution rows with resolved labels), `Compute` (pure projection
//!   over `Hosted::MIME::FromExtension::ROWS` and the contribution fact) and
//!   `Facts` (reads the canonical Rest contribution fact, the pinned editor's
//!   `package.nls.json` label tables and the
//!   `Hosted::MIME::FromExtension::ROWS` source file).
//! - `MUST` keep all three reachable from `Maintain` through the external crate
//!   path (`::AssetTables::{Model, Compute, Facts}`); Maintain's `AssetTables`
//!   keeps the domain adapters (`Derive`, `Gate`, `Render`, `Tests`).
//! - `MUST NOT` depend on `Maintain`; the tables and inputs are pure data with
//!   no registry, CLI or driver.
//!
//! ## Limits
//!
//! - Holds the typed model, normalization and input readers only; Maintain owns
//!   the derivation domain adapter, certificate rendering and gate.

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

pub mod Compute;

pub mod Facts;

pub mod Model;
