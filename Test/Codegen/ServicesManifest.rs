//! # LibraryMaintain::Test::Codegen::ServicesManifest: Services declaration renderer coverage
//!
//! ## Contract
//!
//! - `Render_Produces_Module`: `Codegen::Generator::Services::Render::Fn`
//!   produces the service-bag interfaces and the global `declare var` through
//!   the OXC TypeScript codegen path.
//! - `TypeScript_Module_Renders_Typed_Declarations`: the TypeScript
//!   `Module`/`Declare` renderer emits a typed type alias, documented interface
//!   and `declare var` exactly, and `Machine::Entry::Run::Fn` round-trips an
//!   inline object/array row.
//! - Manifest/declaration parity, fact resolution and generated-output
//!   freshness are owned by the `Services_Parity` and `CodegenCheck` gates.
//!
//! ## Limits
//!
//! - Reads the committed tree; it does not write or regenerate any file.
//! - Static source/fact inspection only; the generated TypeScript is gated by
//!   the shared write stage at its real path.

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

#[path = "ServicesManifest/Render.rs"]
pub mod Render;

#[path = "ServicesManifest/Support.rs"]
pub mod Support;
