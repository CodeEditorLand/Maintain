//! # Template::CargoConfig: the one Topcoat view for every `.cargo/config.toml`
//!
//! ## Contract
//!
//! - `MUST` read the shared source from `CargoConfig/Head.toml` and
//!   `CargoConfig/Tail.toml` through `include_str!`; this module only parses,
//!   merges and renders (mechanism: `include_str!` + `toml_edit::DocumentMut`).
//! - `View::Template::Fn(<Text>) -> impl View + use<>`: renders the composed
//!   Cargo config through `view!`.
//! - `View::Text::Fn(<Hot>) -> Result<String, String>`: parses the shared
//!   source files and `Hot` with `toml_edit`, merges the per-Element hot-crate
//!   tables into `[profile.dev.package]`, appends the shared tail tables and
//!   renders the workspace-root document.
//! - `View::Element::Fn(<Hot>) -> Result<String, String>`: renders an Element
//!   config, which carries only its `[profile.dev.package.<hot>]` tables. The
//!   shared block lives in the workspace root alone: Cargo merges configs
//!   upward and concatenates arrays, so a repeated `[target.*] rustflags` block
//!   would double every flag and a repeated `target-dir` would split the build
//!   into a per-Element target directory.
//! - `Project::Write::Fn(<LandRoot>, <DryRun>) -> Result<bool, String>`:
//!   projects the composed document onto `<LandRoot>/.cargo/config.toml` and
//!   each Element's hot-crate tables onto
//!   `<LandRoot>/Element/<Name>/.cargo/config.toml`.
//! - `MUST NOT` embed TOML text in this file: the source lives in the sibling
//!   `.toml` files (mechanism: `include_str!` only).
//!
//! ## Limits
//!
//! - Preserves only `[profile.dev.package.<hot>]` tables from an existing
//!   Element config; other per-Element divergence is normalized to the shared
//!   source.
//! - Does not create `.cargo/config.toml` for Elements that do not already have
//!   one.
//!
//! Schema index: `CargoConfig` declares its compose, project, source and view
//! children.

pub mod Compose;

pub mod Project;

pub mod Source;

pub mod View;
