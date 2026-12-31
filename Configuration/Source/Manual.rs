//! # Manual: Maintain-owned catalog construction and orchestration for the generated build manual
//!
//! ## Contract
//!
//! - `Catalog::Fn(LandRoot) -> Result<::Manual::Model::Catalog, String>`:
//!   projects the live route tables, profiles, configuration, pairings,
//!   templates and icon recipes into the Manual leaf's catalog type.
//! - `Run::Fn(LandRoot, DryRun, Check) -> Result<bool, String>`: builds the
//!   catalog and runs the Manual leaf renderer/writer through the shared stage
//!   cache.
//! - `MUST` keep Maintain-internal resolution/configuration/cache ownership
//!   here while the Manual leaf crate stays a pure renderer; no behavior, cache
//!   key or report contract changes.
//!
//! ## Limits
//!
//! - Orchestration only; rendering, pages, JSON, text and writes remain in
//!   `::Manual`.

pub mod Catalog;

pub mod Run;
