//! # LibraryMaintain::Test::Codegen::ServicesManifest: Services manifest coverage and parity
//!
//! ## Contract
//!
//! - `Manifest_Covers_Declarations`: the authored typed
//!   `Codegen::Generator::Services::Record::Manifest` table has one row for
//!   every interface in the committed `Services.d.ts` and vice versa, one
//!   `Bag` row whose keys are exactly the `CelServicesProbe` keys, and the two
//!   derived rows
//!   `CelQuickDiffRegistration` and `ShowMessageRequest`.
//! - `Manifest_Facts_Resolve`: every interface/bag fact row resolves by ID,
//!   module, line and `SourceSHA256` and every `FactMember` exists in its
//!   upstream schema.
//! - `Parity_Gate_Passes`: `Gate::Check::Surface::Services_Parity::Fn` accepts
//!   the committed pair.
//! - `Codegen_DryRun_Unchanged`: `Codegen::Generator::Services::Run::Fn(root,
//!   true)` reports no change, so the committed `Services.d.ts` equals the
//!   generator output.
//! - `Render_Produces_Module`: `Codegen::Generator::Services::Render::Fn`
//!   produces the service-bag interfaces and the global `declare var` through
//!   the OXC TypeScript codegen path. `Codegen_DryRun_Unchanged` is the
//!   check-time gate that compares the committed `Services.d.ts` against that
//!   renderer output; the OXC formatting reconciliation is a `Maintain Codegen
//!   Services` regeneration follow-up.
//! - `TypeScript_Module_Renders_Typed_Declarations`: the TypeScript
//!   `Module`/`Declare` renderer emits a typed type alias, documented interface
//!   and `declare var` exactly, and `Machine::Entry::Run::Fn` round-trips an
//!   inline object/array row.
//! - `MUST` fail on any missing, extra, duplicate or unresolved row (mechanism:
//!   equality assertions and `expect`).
//!
//! ## Limits
//!
//! - Reads the committed tree; it does not write or regenerate any file.
//! - Static source/fact inspection only; it does not compile the generated
//!   TypeScript beyond the generator's own parser check.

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

#[path = "ServicesManifest/Manifest.rs"]
pub mod Manifest;

#[path = "ServicesManifest/Render.rs"]
pub mod Render;

#[path = "ServicesManifest/Support.rs"]
pub mod Support;
