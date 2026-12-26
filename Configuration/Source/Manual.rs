//! # Manual: generated build manual for every profile, flavor, shell and icon
//!
//! ## Contract
//!
//! - `Catalog` projects the live route tables, `.vscode/land-config.json`,
//!   `.config/land/profiles.toml`, `.env.Land*` and the icon recipes into one
//!   catalog of profiles, presets, flavors, shells and icons.
//! - `Text` loads the authored per-build `.md.template` sources from
//!   `Configuration/Source/Manual/Text/`, substitutes their `{{Name}}`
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

pub mod Catalog;

pub mod JSON;

pub mod Model;

pub mod Paths;

pub mod Render;

pub mod Run;

pub mod Text;

pub mod Write;
