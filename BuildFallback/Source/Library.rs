//! # BuildFallback: the values a build falls back to
//!
//! Classification (Container/Carrier/Ontology): build mechanism descriptor -
//! default literals are typed value Atoms, not Container rows.
//!
//! ## Contract
//!
//! - `Const: &str = "Element/Mountain"`: the project directory a build falls
//!   back to when neither `--Directory` nor `MOUNTAIN_DIR` states one.
//! - Declares the `Name` and `Prefix` child defaults.
//! - `MUST` each default value is stated once and keeps its shipped literal.
//!
//! ## Limits
//!
//! - Declaration and root default only; `Name` and `Prefix` own the other two
//!   values and the argument parser owns their use.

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

/// The project directory a build falls back to.
pub const Const: &str = "Element/Mountain";

pub mod Name;

pub mod Prefix;
