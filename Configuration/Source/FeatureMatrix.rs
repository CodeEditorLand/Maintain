//! # FeatureMatrix: thin feature-gate x VS Code knowledge view over FeatureCore
//!
//! ## Contract
//!
//! - One typed view over the canonical `FeatureCore` graph: features,
//!   dependencies, capabilities and profiles come from
//!   `FeatureCore::Derive::Fn` (never re-resolved here); only Mountain's Cargo
//!   `cfg(feature)` gate counts (`Cargo::Read`) and the VS Code knowledge
//!   counts from the Rest fact tables under `Element/Rest/Generated/Fact` are
//!   joined in. The view carries no second feature/capability/profile row
//!   table.
//! - `Derive::Domain` adapts the pure `Derive::Fn` to the shared
//!   `Hosted::Derivation::Domain` trait so every Element calls the same
//!   derivation machine; `Derive::Artifacts` renders only the canonical
//!   certificate under `.config/land/generated/feature-matrix/` (no JSON
//!   matrix; canonical rows are `Maintain.FeatureCore` and
//!   `LibraryStore::Derived::FeatureGraph`).
//! - `Validate::Fn` owns the structural invariants (declared features,
//!   feature-gated code, Reactor umbrella, allowed capability values, fact
//!   tables) and reports the non-fatal gaps (opt-in features selected by no
//!   profile, overlay-only tier features).
//!
//! `Contract`, `Cargo` and `Facts` live in the lower `FeatureMatrix` leaf crate
//! (`::FeatureMatrix::{Contract, Cargo, Facts}`); this module keeps `Derive`,
//! `Matrix` and `Validate`.
//!
//! ## Limits
//!
//! - Reads authored/generated sources only; never writes outside
//!   `Derive::Artifacts` (the engine writes them).
//! - Does not replace `Profile_Descriptor` buildability invariants or
//!   `KnowledgeDCE` (tier/define/dispatch decisions); it consumes their sources
//!   and adds the feature x capability x knowledge cross-join.
//! - Knowledge counts are aggregate only; row-level identity and per-profile
//!   slices stay in `KnowledgeDCE`/`ServiceGraph` and the FeatureCore graph.

pub mod Derive;

pub mod Matrix;

pub mod Validate;
