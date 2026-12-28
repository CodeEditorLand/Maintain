//! # Test::TauriConfig: the generated TauriConfig mirrors the reflected fact
//!
//! ## Contract
//!
//! - `GeneratedTauriConfigMatchesTheFact`: every selected row of the
//!   `Upstream::TauriConfig` rows in `Target/Knowledge.redb` appears in
//!   `Element/Mountain/Configuration/Generated/Rest/TauriConfig.rs` with the
//!   same value and `Origin`.
//! - `MUST` skip with `NotEvaluated` when the store table is absent (a fresh
//!   checkout before `Rest Facts`), never fail on absence.
//!
//! ## Limits
//!
//! - Checks containment of the selected consts, not byte equality;
//!   `Eliminate::Stage::Emit::Write` formats the generated module.
//!
//! Because: the Mountain build regenerates the module from the fact; this test
//! pins that the stored projection still reflects the current fact.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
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

#[path = "TauriConfig/Cases.rs"]
pub mod Cases;

#[path = "TauriConfig/Config.rs"]
pub mod Config;
