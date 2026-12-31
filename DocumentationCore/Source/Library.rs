//! # DocumentationCore: the pure documentation primitives
//!
//! ## Contract
//!
//! - Holds the target, scope, policy, header, active-version and verb
//!   primitives shared by Maintain's `Documentation` context: `Active`,
//!   `Header`, `Policy`, `Scope`, `Tree` and `Verb`.
//! - `MUST NOT` depend on `Maintain`; consumers reach the modules through the
//!   external crate path `::DocumentationCore::<Module>`.
//!
//! ## Limits
//!
//! - Primitives only; Maintain's `Documentation` keeps `Publish`, `Render`,
//!   `Run` and `Verify`.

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

pub mod Active;

pub mod Header;

pub mod Policy;

pub mod Scope;

pub mod Tree;

pub mod Verb;
