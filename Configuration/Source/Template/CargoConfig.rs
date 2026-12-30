//! # Template::CargoConfig: the one Topcoat view for every `.cargo/config.toml`
//!
//! ## Contract
//!
//! - `MUST` read the shared source from `CargoConfig/Head.toml` and
//!   `CargoConfig/Tail.toml` through `include_str!`; this module only parses
//!   and renders (mechanism: `include_str!` + `toml_edit::DocumentMut`).
//! - `View::Template::Fn(<Text>) -> impl View + use<>`: renders the composed
//!   Cargo config through `view!`.
//! - `View::Text::Fn() -> Result<String, String>`: parses the shared head and
//!   tail source files with `toml_edit` and renders the workspace-root
//!   document. The head owns every `[profile.dev.package.*]` table, including
//!   the workspace hot-crate set.
//! - `Project::Write::Fn(<LandRoot>, <DryRun>) -> Result<bool, String>`:
//!   projects the composed document onto `<LandRoot>/.cargo/config.toml`.
//! - `MUST NOT` embed TOML text in this file: the source lives in the sibling
//!   `.toml` files (mechanism: `include_str!` only).
//! - `MUST NOT` write a per-Element `.cargo/config.toml`: Cargo reads config
//!   from the working directory upward, so a per-Element profile table gave the
//!   same shared crate a different opt-level depending on the directory cargo
//!   ran from and split the shared `Target` into duplicate artifacts.
//!
//! ## Limits
//!
//! - Does not create or delete files; it projects only the workspace-root
//!   config.
//!
//! Schema index: `CargoConfig` declares its compose, project, source and view
//! children.

pub mod Compose;

pub mod Project;

pub mod Source;

pub mod View;
