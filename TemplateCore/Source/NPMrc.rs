//! # Template::NPMrc: the one Topcoat view for every repository's `.npmrc`
//!
//! ## Contract
//!
//! - `MUST` read the canonical `.npmrc` source from `NPMrc/Source.npmrc`
//!   through `include_str!`; this module only parses and renders (mechanism:
//!   `include_str!` + `view!`).
//! - `Template::Fn() -> impl View + use<>`: renders the parsed key/value lines
//!   through `view!` (one centralized template, no hand-copied per-repository
//!   files).
//! - `Text::Fn() -> Result<String, String>`: resolves `Template::Fn` through
//!   `Template::Render::Fn`.
//! - `Write::Fn(<LandRoot>, <DryRun>) -> Result<bool, String>`: writes the
//!   rendered `.npmrc` to `<LandRoot>/.npmrc` and every
//!   `<LandRoot>/Element/<Name>/.npmrc` when the bytes differ; returns whether
//!   any file changed.
//! - `MUST NOT` embed `.npmrc` text in this file: the source lives in the
//!   sibling `NPMrc/Source.npmrc` file (mechanism: `include_str!` only).
//! - `MUST NOT` hand-edit a repository `.npmrc`: every copy is a projection of
//!   this template (mechanism: `Write::Fn` overwrites drift on the next run).
//!
//! ## Limits
//!
//! - Does not decide the values; `NPMrc/Source.npmrc` is the current decision
//!   projection until a Store decision row owns it.
//! - Does not descend into nested directories; only direct Element repositories
//!   are projected.
//!
//! Schema index: `NPMrc` declares its five leaves.

pub mod Lines;

pub mod Source;

pub mod Template;

pub mod Text;

pub mod Write;
