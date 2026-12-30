//! # RunVariable: the variable names the run arguments read
//!
//! ## Contract
//!
//! - `Schema index`: declares `DependencyEnvironmentVariable`,
//!   `DirEnvironmentVariable`, `LevelEnvironmentVariable`,
//!   `LiveReloadPortEnvironmentVariable`, `NodeEnvironmentVariable`,
//!   `NodeVersionEnvironmentVariable`, `ProfileEnvironmentVariable`,
//!   `WorkbenchEnvironmentVariable`.
//! - `MUST` keep every variable name as its shipped literal.
//!
//! ## Limits
//!
//! - Declaration only: each child owns its own literal; `RunArgument`
//!   reads them as clap environment names.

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

pub mod DependencyEnvironmentVariable;

pub mod DirEnvironmentVariable;

pub mod LevelEnvironmentVariable;

pub mod LiveReloadPortEnvironmentVariable;

pub mod NodeEnvironmentVariable;

pub mod NodeVersionEnvironmentVariable;

pub mod ProfileEnvironmentVariable;

pub mod WorkbenchEnvironmentVariable;
