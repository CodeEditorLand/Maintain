//! # Dependency: one typed upstream and dependency pin manifest and its projections
//!
//! ## Contract
//!
//! - `Manifest::Static()` is the one authored source of truth for the pinned VS
//!   Code revision and version, the Tauri, Electron, Node.js and pnpm versions,
//!   the pinned upstream product extensions and the repository gitlinks;
//!   `Manifest::Load(Root)` adds the Cargo crate pins projected from the root
//!   `Cargo.toml` `[workspace.dependencies]` and `[patch.crates-io]` tables.
//! - `Project` reads the existing pin targets (`Cargo.toml`, `package.json`,
//!   `.nvmrc`, `pnpm-workspace.yaml`, `pnpm-lock.yaml`, `.gitmodules` and the
//!   upstream `product.json`, `package.json` and `.nvmrc`) into one typed
//!   projection.
//! - `Drift` compares the manifest against the projection and reports every
//!   mismatch; `Provenance` digests the manifest and its projected targets.
//! - `Check::Run` is the validator entry registered as `dependency-pins`.
//! - MUST NOT write any file or run cargo or Node.
//!
//! ## Limits
//!
//! - The projections are read-only; the manifest does not rewrite `Cargo.lock`,
//!   `pnpm-lock.yaml` or gitlinks. Pin changes stay explicit commits in each
//!   owner repository.
//! - `pnpm-workspace.yaml` is scanned for the pinned `overrides` and
//!   `packageExtensions` entries only (no YAML parser dependency); the rest of
//!   the file is not interpreted.
//!
//! Because: pins used to be scattered across manifests, submodule gitlinks and
//! upstream product files; one typed registry lets drift be detected without a
//! build.

pub mod Check;

pub mod Crate_Pin;

pub mod Drift;

pub mod Extension;

pub mod Gitlink;

pub mod Manifest;

pub mod Package_Manager;

pub mod Project;

pub mod Provenance;

pub mod Toolchain;

pub mod Upstream;
