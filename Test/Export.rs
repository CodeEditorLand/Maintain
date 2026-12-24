//! # LibraryMaintain::Test::Export: tests for `Build::Driver::Export`
//!
//! ## Contract
//!
//! - `Export::Run(<Plan>, <Context>)`: folds each planned step through its
//!   handler; `resolve` and `derive` report `Ran` with a 64-character hex
//!   digest, command and gate.
//! - Refuses an unknown hook by name when no handler matches (mechanism:
//!   `Result` carrying `unknown export hook: <Name>`).
//! - `Export::Handler_For(<Hook>)`: resolves every
//!   `Store::Workflow::Procedure::Export_Handlers` hook and returns `None` for
//!   `retire`.
//! - `MUST` digest a present bundle or refuse its absence naming the path, and
//!   digest the profile for `settle`.
//! - `package` verifies the pre-existing distribution artefact a non-empty
//!   signing, notarization or updater setting asks for, and refuses naming the
//!   configured setting when the host cannot perform the check or the fixture
//!   bundle carries no verifiable artefact.
//! - Every declared export hook dispatches through `Handler_For` and the
//!   runner: a one-step plan for each
//!   `Store::Workflow::Procedure::Export_Handlers` hook is marked `Ran` or
//!   `Refused`, never refused as an unknown hook; `retire` and an unknown hook
//!   have no handler.
//! - `distribution_script_verbs_are_declared`: `Script::Contract::Verb::Enum`
//!   exposes the `Sign`, `Notarize` and `Updater` names as `clap::ValueEnum`
//!   data, and `Script::Release::Updater::Fn` signs updater artefacts, refuses
//!   an unsigned artefact without a signing key, and writes
//!   `bundle/updater/latest.json` from `LAND_UPDATER_BASE_URL`.
//!
//! ## Limits
//!
//! - The refusal test uses a one-step plan, so it does not assert that later
//!   steps stay `Pending`.
//! - Uses a temporary fixture root and does not exercise a real bundle build.
//! - Nothing at this level: an assertion failure fails the test.
//!
//! Test harness: the test functions share the `Planned`, `Context`,
//! `PackageRefusal`, `DispatchContext` and `Environment` fixtures.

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

#[path = "Export/Cases.rs"]
pub mod Cases;

#[path = "Export/Support.rs"]
pub mod Support;
