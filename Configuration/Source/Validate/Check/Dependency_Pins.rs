//! # Validate::Check::Dependency_Pins: the typed dependency manifest agrees with every pin target
//!
//! ## Contract
//!
//! - `Run(Options)`: project the root `Cargo.toml`, `package.json`, `.nvmrc`,
//!   `Element/Rest/package.json`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`,
//!   `.gitmodules` and the upstream Editor `product.json`, `package.json` and
//!   `.nvmrc`, then compare them with `Dependency::Manifest::Load(Root)`.
//! - `MUST` report every pin mismatch as an `Error`; a checked-out submodule
//!   differing from its recorded gitlink and the upstream Node.js/pnpm pins
//!   differing from Land's pins are `Warning`s; the provenance digest is an
//!   `Info` row.
//! - MUST NOT write anything or run cargo or Node; the only process it starts
//!   is read-only `git ls-files`, `git ls-tree` and `git rev-parse`.
//!
//! ## Limits
//!
//! - Delegates all logic to `Dependency::Check::Run`; this leaf is only the
//!   validator harness adapter.
//!
//! Because: pins are spread across several manifests and nested gitlinks; one
//! validator keeps them aligned with the one typed manifest.

/// Run the dependency-pin drift check.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	::Dependency::Check::Run(&Options.Root_Path())
}

use ::ValidateModel::{Options, Report};
