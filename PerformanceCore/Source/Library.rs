//! # PerformanceCore: the pure performance benchmark vocabulary
//!
//! ## Contract
//!
//! - Holds the benchmark table, report contract, evaluation policy and
//!   stage-cache store shared by Maintain's `Performance` context: `Catalog`,
//!   `Contract`, `Evaluate`, `Model` and `Store`.
//! - `MUST` keep every threshold relative (basis points); no absolute time,
//!   byte or count ceiling lives in a row.
//! - `MUST NOT` depend on `Maintain`; consumers reach the modules through the
//!   external crate path `::PerformanceCore::<Module>`.
//!
//! ## Limits
//!
//! - Vocabulary, evaluation and cache-slot primitives only; Maintain's
//!   `Performance` keeps `Command`, `Gate`, `Metrics` and `Trace`.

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

pub mod Catalog;

pub mod Contract;

pub mod Evaluate;

pub mod Model;

pub mod Store;
