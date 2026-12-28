//! # Ownership: generated artifact ownership map and emit-path gate
//!
//! ## Contract
//!
//! - `Contract`: schema, projection paths, owner/crate spelling, storage and
//!   finding vocabulary.
//! - `Model`: typed `Producer`, `Artifact`, `Finding` and `Map` rows.
//! - `Collect::Build`: derives the one ownership map from the generation ledger
//!   (`Element/Maintain/Model/Generation.json`) plus filesystem facts; no
//!   parallel hand-maintained artifact table.
//! - `Render`: deterministic typed Rust/TS projections and the TOML map
//!   artifact.
//! - `Emit`: write-if-changed emitter for the three projections; `Emit::Check`
//!   reports stale projections without writing.
//! - `Check`: ownership gate failing on an artifact without owner/producer, a
//!   missing declared artifact, an internal JSON artifact, a producer source
//!   writing/referencing outside its owned paths, or a consumer read that is
//!   not declared for it. `Check::Validate` is the `Validate::Registry`
//!   adapter.
//! - `Ratchet`: shrink-only typed baseline of accepted legacy findings;
//!   `Check::Fn` and `Check::Validate` block only findings outside it while
//!   keeping every accepted finding visible as a warning.
//! - `Domain`: `Hosted::Derivation::Domain` adapter (`Maintain.Ownership`).
//!
//! ## Limits
//!
//! - Collection is static (ledger + filesystem + source literals); it never
//!   runs generators or writes `Target`.
//! - Registration in `Derivation::Catalog`, `Validate::Registry`,
//!   `Gate::Derivation` and the CLI verb table is owned by the registry
//!   unification lane; see the inspection report for the exact wiring lines.

pub mod Check;

pub mod Collect;

pub mod Contract;

pub mod Domain;

pub mod Emit;

pub mod Model;

pub mod Ratchet;

pub mod Render;

#[cfg(test)]
mod Tests;
