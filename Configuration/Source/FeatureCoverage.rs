//! # FeatureCoverage: the automatic feature/capability taxonomy and per-profile coverage view
//!
//! ## Contract
//!
//! - Derives the user-facing feature/capability taxonomy from the Rest
//!   `Store::Upstream::FeatureArea` fact and the typed policy/resolution owners
//!   (`Rest::Exclude::BuiltIn`, `Common::Disable::Policy`, `FeatureCore::
//!   ServicePlan`, `FeatureCore::ProfileSurfaces`, `Store::Derived::{Surface,
//!   Protocol, MainThreadProtocol, Container}`) into one feature row per
//!   upstream area and one cell per `(feature, generated profile)` with the
//!   closed class `Stock`/`NativeGlue`/`Disabled`/`Gap`.
//! - `Derive::Domain` implements `Hosted::Derivation::Domain`
//!   (`Maintain.FeatureCoverage`, version `feature-coverage/1`); `Render` emits
//!   the canonical certificate and publishes the
//!   `FeatureArea`/`FeatureCoverage` derived rows; `Validate` owns the
//!   exhaustiveness gates and reports the non-fatal gap rows.
//! - `Validate::Check` enforces every exhaustiveness invariant (counts, unique
//!   ids, contribution mapping, cell completeness, variant group coverage); a
//!   missing store, fact or derived row kind is a loud failure, never an empty
//!   consistent taxonomy. The former `FeatureCoverageCheck` derivation gate was
//!   removed in task-370.
//!
//! ## Limits
//!
//! - `::FeatureCoverage::{Contract, Model}` live in the lower leaf crate; this
//!   module owns only the Maintain derivation, rendering and validation.
//! - Does not write the coverage matrix document; `ToolsCore::CoverageMatrix`
//!   renders it from the derived rows.

pub mod Derive;

pub mod Render;

pub mod Validate;
