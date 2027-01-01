//! # Template::EnvironmentLayerDescriptor: the one canonical env, inventory and route-alias descriptor
//!
//! ## Contract
//!
//! - `Source`: the one authored descriptor of every layered `.env.Land*`
//!   key/value row and prose block, the land-config inventory layer
//!   layout/comments and the `profile_aliases` and `env_prefixes` route rows.
//! - `Model`: the typed row shapes (`Chunk`, `Sample`, `Layer`,
//!   `Inventory_Layer`).
//! - `Render`: renders every env file, `.Sample` fallback, the land-config
//!   generated-region bodies and the `.gitignore` `environment-ignores` body
//!   from `Source` and `Hosted::Environment::Vocabulary`; `Digest` owns the
//!   semantic input identity; `Validate` owns the descriptor, vocabulary-layout
//!   and `turbo.json` coverage invariants; `Project` writes the digest-keyed
//!   write-if-changed projections.
//! - `MUST` be the only authored source for those files: `Maintain Codegen
//!   Profiles` (and `--Check`), `Maintain Template` (and `--Check`) and the
//!   `TemplateCheck` gate project and verify every byte through `Project::Fn`.
//! - `MUST` preserve `.Sample` fallback semantics consumed by
//!   `Substrate/Constructive`, `BuildEnvironment::Plist`, `turbo.json` and
//!   `Documentation/GitHub/EnvironmentVariables.md`.
//!
//! ## Limits
//!
//! - Does not author the non-environment land-config sections (`binary`, `cli`
//!   settings, `features`, `profiles`, `templates`, `workbench`); those stay
//!   hand-authored around the generated regions.
//! - Does not own the environment-variable vocabulary:
//!   `Hosted::Environment::Registry` owns the typed rows/accessors,
//!   `Hosted::Environment::Vocabulary` owns the external inventory rows and
//!   derived overlay keys; `Validate::Fn` checks every active layer key through
//!   `Vocabulary::Known` and `Validate::Turbo` checks `turbo.json` coverage.
//!
//! Schema index: `EnvironmentLayerDescriptor` declares its source, model,
//! render, digest, validate and project leaves.

/// Provenance producer named by the generated environment projections.
pub const Generator_ID: &str = "Maintain Template";

/// Domain id recorded for the generated environment projections.
pub const Domain_ID: &str = "Maintain.Template.EnvironmentLayerDescriptor";

/// Exact regeneration command for the generated environment projections.
pub const Regen: &str = "cargo run -q -p Maintain -- Codegen Profiles";

pub mod Digest;

pub mod Model;

pub mod Project;

pub mod Render;

pub mod Source;

pub mod Validate;

#[cfg(test)]
#[path = "Tests.rs"]
mod Tests;
