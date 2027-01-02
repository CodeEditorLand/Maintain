//! # LibraryMaintain::Test::Build::Route: profiles and overlays mapped onto the single Route record
//!
//! ## Contract
//!
//! - `Tables` derives the Route record tables from the canonical
//!   `Common::Domain::Route::{Routes, Presets, Profiles, Overlays}` owners: 52
//!   route descriptors (50 numbered `R1`..`R50` plus the two `R24` variants),
//!   23 `PRESETS`, 47 `PROFILES` (equal to `Profiles::Const`), 17 `OVERLAYS`; no
//!   hand-maintained `EXTRA_PROFILES` table remains.
//! - Every profile declared in `Land/.vscode/land-config.json` is mapped by
//!   `PROFILES` (none discarded); every `.env.Land.*` overlay file in `Land`
//!   (excluding `.Sample`) is mapped by `OVERLAYS` (none discarded).
//! - `For_Profile` maps representative route profiles onto Route/Variant rows:
//!   debug-server -> Server/R2/Mountain/Server; debug-sidecar ->
//!   Sidecar/R3/Mountain/Static; debug-static -> Static/R4/Mountain/Static;
//!   debug-ipc -> IPC/R44/Bundled-Workbench/workbench/Boot; debug-embedded ->
//!   Embedded/R30/Bundled-Workbench/workbench/Boot; debug-minimal ->
//!   Minimal/R31/Bundled-Workbench/workbench/Boot; debug-headless ->
//!   Headless/R33/Node/ExtensionHost; debug-remote ->
//!   Remote/R12/Mountain/Static; debug-worker -> Worker/R10/Mountain/Static;
//!   debug-electron -> Electron/R7/Electron/Desktop; debug-browser-bundled ->
//!   WorkerBrowser/R23/Bundled-Browser/browser/Boot; debug-bundled-all ->
//!   Bundled/R14/Bundled-Workbench/four packs/Boot; web-browser ->
//!   ServerBrowser/R1/Browser/Server; debug-mountain -> Sidecar/R3.
//! - `Environment_Pairs` carries `LandRoute`, `LandPreset`, `Variant`, `Pack`,
//!   `Boot`, `Product`.
//! - `For_Overlay` maps `Bundled` to the Bundled preset row and keeps the
//!   tier-only overlays with `Preset: None`; an unknown profile/overlay is
//!   `None`.
//! - `Shells()` and `Route_Of` read the reflected `Upstream::RouteShell` rows
//!   in `Target/Knowledge.redb` when present: `Shells()` equals the ten fact
//!   `Variant`s and `Route_Of("Browser") == "R1"`, `Route_Of("Mountain") ==
//!   "R3"`, `Route_Of("Node") == "R33"`; the test skips when the store table is
//!   absent.
//! - `MUST` fail on any violation; no silent skip.
//!
//! ## Limits
//!
//! - Reads the Route record source and the Land config/overlay listing; it does
//!   not run a build.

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

#[path = "Route/Route.rs"]
pub mod Route;

#[path = "Route/Support.rs"]
pub mod Support;
