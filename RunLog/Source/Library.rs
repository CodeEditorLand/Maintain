//! # RunLog: the run's status lines
//!
//! ## Contract
//!
//! - `Complete::Fn`, `Failure::Fn`, `Header::Fn`, `HotReload::Fn`, `Start::Fn`,
//!   `Success::Fn`, `Warning::Fn` and `Watch::Fn` write the run's status lines.
//! - `MUST NOT` rewrite the line text or colours; they are the output contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its line
//!   contract.
//!
//! Schema index: `Log` declares its child modules.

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

pub mod Line;

pub mod Status;
