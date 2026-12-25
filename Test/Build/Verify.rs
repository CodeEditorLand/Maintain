//! # LibraryMaintain::Test::Build::Verify: the verification manifest is derived from the build's facts
//!
//! ## Contract
//!
//! - `WritesManifestFromRouteProductHostAndDiscard`:
//!   `Build::Driver::Verify::Fn` for `debug-mountain` writes
//!   `Target/Verify/Manifest.json` whose `Profile`, `Preset`, `Variant`,
//!   `RouteBanner`, `DocumentMarker`, `Sidecars`, `Resources` and
//!   `Ipc.AllowNoop` match the owning registries (Route row, product identity,
//!   Sidecar preset row, Host resolution, discard vocabulary), and carries
//!   `Producer` and `Digest`.
//! - `MUST` fail on any violation; no silent skip.
//!
//! ## Limits
//!
//! - Writes the real `Target/Verify/Manifest.json` (the stored artefact); it
//!   does not run a full build.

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

#[path = "Verify/Manifest.rs"]
pub mod Manifest;

#[path = "Verify/Support.rs"]
pub mod Support;
