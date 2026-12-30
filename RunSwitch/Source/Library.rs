//! # RunSwitch: the environment-driven run switches
//!
//! ## Contract
//!
//! - `Schema index`: declares `Debug` (the debug flag), `HotReload` (the
//!   hot-reload switch), `Watch` (the watch-mode switch) and `Apply` (writing
//!   the switches into the child environment).
//! - `MUST` keep the variable names as the `RunFallback` literals.
//!
//! ## Limits
//!
//! - Reads only the supplied map; does not read the process environment or
//!   flags.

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

pub mod Apply;

pub mod Debug;

pub mod HotReload;

pub mod Watch;
