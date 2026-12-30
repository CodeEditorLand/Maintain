//! # ToolsCore: the pure Rust-owned Tauri, build and NLS maintenance utilities leaf
//!
//! ## Contract
//!
//! - Holds the pure tool utilities and validators shared by Maintain's `Tools`
//!   dispatch and the Validate/Gate/CLI consumers without compiling the
//!   Tauri-surface and derivation adapters: `BuildConfig`, `CoverageMatrix`,
//!   `NLS`, `PruneIncremental`, `TauriConfig`, `TauriGlobalAPI` and
//!   `TauriScripts`.
//! - `MUST` read structured inputs through the shared parsers: `serde_json` for
//!   JSON, `toml` for TOML and `Syntactic::TypeScript::Parse` (OXC) for
//!   JavaScript/TypeScript text.
//! - `MUST NOT` depend on `Maintain`; consumers reach the utilities through
//!   the external crate path `::ToolsCore::<Module>`.
//!
//! ## Limits
//!
//! - Pure utilities only; Maintain's `Tools` keeps the `Tools.rs` verb
//!   dispatch, `TauriSurface`, `TauriPatchBoundary` and `Derive` adapters.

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

pub mod BuildConfig;

pub mod CoverageMatrix;

pub mod NLS;

pub mod PruneIncremental;

pub mod TauriConfig;

pub mod TauriGlobalAPI;

pub mod TauriScripts;
