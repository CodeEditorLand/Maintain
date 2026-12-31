//! # BuildEnvironment: the variables a bundle carries
//!
//! Classification (Container/Carrier/Ontology): build mechanism descriptor —
//! environment variable names are typed value Atoms, not Container rows.
//!
//! ## Contract
//!
//! - Declares the two children of the bundle environment: `Cocoon`, the
//!   tier-define variable name, and `Plist`, the `LSEnvironment` collector.
//! - `MUST` each variable name is stated once and the collector and the child
//!   process share that spelling.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only schema index; the children own the
//!   collector and the variable name.
//!
//! Schema index: `Environment` declares the bundle environment.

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

pub mod Cocoon;

pub mod Plist;
