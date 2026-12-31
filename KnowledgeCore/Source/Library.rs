//! # KnowledgeCore: the Maintain knowledge records and operations leaf
//!
//! ## Contract
//!
//! - Holds the pure Maintain knowledge submodules shared by the CLI, Console
//!   and tests without compiling Maintain's Pages/Placement build adapters:
//!   `Ask`, `Claim`, `Dispatch`, `Duplicate`, `Ingest`, `Publish`, `Reconcile`,
//!   `Round` and `Workaround`.
//! - `MUST` read and write the typed store through the lower `Knowledge` leaf
//!   crate (`::Knowledge::<Child>`), `Store`, `Tabular`, `Kernel`, `Hosted`,
//!   `Runtime`, `Identity`, `Generator`, `Resolve` and `Verify`; no Maintain
//!   dependency.
//! - `MUST NOT` re-export another crate's items; consumers reach the modules
//!   through the external crate path `::KnowledgeCore::<Module>`.
//!
//! ## Limits
//!
//! - Pure records and operations only; `Pages` and `Placement` stay in
//!   Maintain's `Knowledge` context because they read the Build pipeline.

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

pub mod Ask;

pub mod Claim;

pub mod Dispatch;

pub mod Duplicate;

pub mod Ingest;

pub mod Publish;

pub mod Reconcile;

pub mod Round;

pub mod Workaround;
