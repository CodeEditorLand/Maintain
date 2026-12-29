//! # FeatureConformance: the feature x strategy x flavor conformance matrix
//!
//! ## Contract
//!
//! - `Model`: typed matrix rows: 96 resolved profiles, one row per FeatureCore
//!   feature and capability with 16 plan x flavor cells (`Legacy`/non-Reactor
//!   and `Reactor` x `Tauri`, `Electron`, `RestNode`, `RestBrowser`,
//!   `Headless`, `Embedded`, `Minimal`, `GroveWASMWorker`), explicit
//!   per-profile assignments, omission policy rows, Legacy/Reactor parity rows,
//!   behavior-loss regressions against the accepted baseline, invariants,
//!   findings, counts and digest.
//! - `Facts`: reads the one canonical registry (`FeatureCore::Registry`), the
//!   one canonical resolver (`FeatureCore::Resolve::All`), the owning Cargo
//!   manifests, the committed baseline and the fork scan. Never declares a
//!   second feature, profile or availability table.
//! - `Compute`: pure join and classification: every available cell records its
//!   availability, strategy, default-vs-opt-in selection and registry policy;
//!   every unavailable cell records an explicit omission policy
//!   (`NotApplicable`, `ReactorOnly`, `LegacyOnly`, `OptInRequired`,
//!   `BuildOnly`, or the failing `DeclaredUnavailable`/`Unclassified`).
//! - `Validate`: invariants over the assembled matrix (profiles, registry,
//!   classification, coverage, accepted omissions, parity, selection,
//!   requirements, hooks, canonical registry/fork drift, strategy,
//!   capabilities, baseline, zero error findings).
//! - `Baseline`: the behavior-loss ratchet: `Build`/`Diff`/`Read` and the
//!   explicit `Write` used only by `--AcceptBaseline`.
//! - `Render`: deterministic `Report.md` and the canonical `Land.Certificate/1`
//!   certificate with provenance.
//! - `Derive::Domain`: the `Hosted::Derivation::Domain` adapter
//!   (`Maintain.FeatureConformance`, version `feature-conformance/2`),
//!   registered in `Derivation::Catalog` and callable through
//!   `Hosted::Derivation::Machine::{Derive,Emit,Check}` and the `Maintain
//!   FeatureConformance [--Check] [--AcceptBaseline]` verb.
//! - `Gate`: freshness, invariant, parity and behavior-loss gate consumed by
//!   `Maintain Gate` (`FeatureConformanceGate`) and `Maintain
//!   FeatureConformance --Check`.
//!
//! ## Limits
//!
//! - The matrix is a projection: FeatureCore owns declarations and resolution;
//!   this module owns conformance classification, omission policy, parity and
//!   regression decisions.
//! - Generated outputs are `.config/land/generated/feature-conformance/
//!   {Report.md,Certificate.json}`; the accepted baseline is the generated
//!   typed Rust projection
//!   `Element/Maintain/Configuration/FeatureConformance/Baseline.rs` compiled
//!   into `Baseline::Projection` and changes only through `--AcceptBaseline`.
//! - `Machine::Emit` never writes the baseline; `Gate::Check` never writes.

pub mod Baseline;

pub mod Compute;

pub mod Contract;

pub mod Derive;

pub mod Facts;

pub mod Flavor;

pub mod Fork;

pub mod Gate;

pub mod Model;

pub mod Render;

pub mod Validate;

#[cfg(test)]
mod Tests;
