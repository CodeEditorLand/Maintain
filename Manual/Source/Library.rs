//! # Manual: generated build manual for every profile, flavor, shell and icon
//!
//! ## Contract
//!
//! - `Model` carries the catalog of profiles, presets, flavors, shells and
//!   icons; Maintain's `crate::Manual::Catalog` projects the live route tables,
//!   `.vscode/land-config.json`, `.config/land/profiles.toml`, `.env.Land*` and
//!   icon recipes into it.
//! - `Text` loads the authored per-build `.md.template` sources from
//!   `Element/Maintain/Manual/Source/Text/`, substitutes their `{{Name}}`
//!   variables and supplies fallback layouts for builds without authored text.
//! - `Render` turns the catalog into Topcoat-rendered Markdown pages.
//! - `JSON` exports the same catalog as `Documentation/Manual/index.json`.
//! - `Write` publishes the pages and calls the existing icon generator for
//!   every icon variant; `Check` compares instead of writing.
//! - `Maintain Manual` is the command entry point.
//!
//! ## Limits
//!
//! - Describes build identity, selection, launch and operating conditions; it
//!   does not describe the internal implementation of the editor.
//! - Does not replace `Building.md` or `BuildPipeline.md`; it is the generated
//!   per-build reference those pages link to.
//! - Icons are generated from `Element/Mountain/app-icon.svg` (and
//!   `app-icon-reactor.svg` for the Reactor variant) through the same
//!   `Icon::Fn::Ensure` entry point the build driver uses.
//! - Template variables are plain text blocks; authored sources are expanded
//!   once and are not recursively evaluated.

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

#[macro_use]
pub mod Lexeme;

/// Provenance producer named by the generated build manual.
pub const Generator_ID: &str = "Maintain Manual";

/// Domain id recorded for the generated build manual.
pub const Domain_ID: &str = "Maintain.Manual";

/// Exact regeneration command for the generated build manual.
pub const Regen: &str = "cargo run -q -p Maintain -- Manual";

/// Typed provenance identity shared by every generated manual page.
pub fn Provenance() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(Generator_ID, "", Domain_ID, Regen)
}

pub mod JSON;

pub mod Model;

pub mod Pages;

pub mod Paths;

pub mod Render;

pub mod Run;

pub mod Text;

pub mod Write;
