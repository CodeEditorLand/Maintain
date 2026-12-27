//! # Build::Transaction::Mountain::Tauri: Tauri configuration handoff
//!
//! ## Contract
//!
//! - `Configure_Tauri(<Directives>, <Environment>) -> Result<(), Box<dyn
//!   std::error::Error>>`: mutates the Tauri configuration for the active tier
//!   scheme, sets the package version, materializes
//!   `Sky/Target/Static/Application` from the Rest tree, and writes the file
//!   back.
//! - `Materialize_Static_Application()`: ensures
//!   `Element/Sky/Target/Static/Application/{vs,extensions,extensions.manifest.
//!   json,node_modules.asar,product.json}` and `Sky/Target/Static/node_modules`
//!   (the `importAMDNodeModule` root: `_VSCODE_FILE_ROOT` +
//!   `vs/../../node_modules`) exist as real files copied from the Rest tree
//!   before Mountain compiles, so the embedded `frontendDist` (`../Sky/Target`)
//!   serves `/Static/Application/*` and `/Static/node_modules/*` instead of
//!   falling back to `index.html`. No symlinks: the bundle is self-contained
//!   and a link into another Element's `Target` would dangle when that tree is
//!   cleaned. Skips when `Sky/Target` does not exist; refuses when the Rest
//!   tree is missing `out/vs` (names the Rest server producer).
//! - `Ensure_Extensions_Manifest()`: panics when no Tauri `Host_Entry` places
//!   `extensions.manifest.json` or when that file is missing.
//! - `MUST` leave the build-variant shape (`build.frontendDist`,
//!   `bundle.resources`) out of the tracked `tauri.conf.json`: the CLI
//!   `--config` override (`Build::Resolution::Host::Resolve::Fn`) carries it
//!   and Tauri passes the merged config through `TAURI_CONFIG` to the build
//!   script and `generate_context!`.
//! - `MUST` watch `Cargo.toml`, `tauri.conf.json` and `tauri.conf.json5` as
//!   build inputs.
//! - Refuses a missing manifest before `tauri_build::build()` validates
//!   resource paths (mechanism: `panic!`).
//!
//! ## Limits
//!
//! - Leaves the configuration untouched when `tauri_build::is_dev()` holds.
//! - Does not verify that resource source files exist.
//! - Does not select `tauri.conf.prod.json`: the tracked `tauri.conf.json` is
//!   the base config and the per-host `--config` override carries the effective
//!   release and dev shape.

pub mod Configure_Tauri;

pub mod Materialize_Static_Application_At;

pub mod Asset_Plan;

#[cfg(feature = "Reactor")]
pub mod Asset_Proactor;

pub mod Prepare_Frontend;

pub mod Copy_Or_Replace;

pub mod Ensure_Extensions_Manifest;

pub mod Embedded_Assets;

pub mod Clear_Resource_Destination;
