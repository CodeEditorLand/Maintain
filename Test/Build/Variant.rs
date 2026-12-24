//! # LibraryMaintain::Test::Build::Variant: the shell/route mapping consumed by Maintain Pages and Build
//!
//! ## Contract
//!
//! - `Route_Of` and `Shells` read the reflected `routeShell.json` fact
//!   (`Element/Rest/Generated/Fact/routeShell.json`), matching Sky's
//!   `Source/Shell/RouteShell.ts` `ShellTable` for all ten shell names (Browser
//!   R1, BrowserProxy R8, Electron R7, Mountain R3, Node R33, Bundled/Browser
//!   R40, Bundled/Electron R7, Bundled/Sessions R40, Bundled/Workbench R30,
//!   Mountain/WebviewHost R35); the authored list is fallback only.
//! - `Canonical_Route` accepts Wind route ids `R1`..`R43` (case-insensitive)
//!   and the twelve presets, and returns `None` for `R0`, `R44`, `R`, and
//!   non-preset names.
//! - `Route_Env` maps a Wind route id or preset to `LandRoute=<record>`, a
//!   shell name to `LandRoute=<Route_Of(Shell)>` + `Variant=<canonical>`, empty
//!   to no env, and refuses anything else naming the known shells, routes and
//!   presets.
//! - `Apply_Shell` writes `Variant`, `LandRoute`, `Pack`, `Boot` and the
//!   workbench flag for a shell (Bundled/Workbench -> Pack `workbench`, Boot
//!   `true`, LandRoute `R30`).
//! - `MUST` fail on any violation; no silent skip.
//!
//! ## Limits
//!
//! - Does not run `Pages`/`astro build`; it pins the resolution and env the
//!   build consumes.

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

#[path = "Variant/Environment.rs"]
pub mod Environment;

#[path = "Variant/Route.rs"]
pub mod Route;
