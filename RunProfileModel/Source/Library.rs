//! # RunProfileModel: one run profile and its settings
//!
//! ## Contract
//!
//! - `Schema index`: declares `Config` (the run settings of a profile), `Entry`
//!   (one run profile) and `Settings` (the run settings of a profile).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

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

pub mod Config;

pub mod Entry;

pub mod Settings;
