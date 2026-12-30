//! # Ownership: generated artifact ownership map and emit-path gate
//!
//! ## Contract
//!
//! - `Contract`: schema, projection paths, owner/crate spelling, storage and
//!   finding vocabulary.
//! - `Model`: typed `Producer`, `Artifact`, `Finding` and `Map` rows.
//! - `Collect::Build`: derives the one ownership map from the typed
//!   generation-ledger view (`Registry::Ledger::Fn()`) plus filesystem facts;
//!   no parallel hand-maintained artifact table.
//! - `Render`: deterministic TOML map artifact.
//! - `Emit`: write-if-changed emitter for the projection; `Emit::Check` reports
//!   a stale projection without writing.
//! - `Check`: ownership gate failing on an artifact without owner/producer, a
//!   missing declared artifact, an internal JSON artifact, a producer source
//!   writing/referencing outside its owned paths, a consumer read that is not
//!   declared for it, or two checked-in generated artifacts with identical
//!   content. `Check::Validate` is the `Validate::Registry` adapter.
//! - `Manifest`: content-addressed generated-artifact manifest
//!   (`Land.ArtifactManifest/1`: digest -> sorted artifact paths) and
//!   duplicate-content detection over the ownership map's generated file rows;
//!   `Check::Audit` appends one `DuplicateArtifactContent` finding per mirrored
//!   path.
//! - `Ratchet`: shrink-only typed baseline of accepted legacy findings;
//!   `Check::Fn` and `Check::Validate` block only findings outside it while
//!   keeping every accepted finding visible as a warning.
//! - `Size`: relative size budgets for generated Rust/TS tables, manifests,
//!   bundles, packages, databases and shared cache outputs; derived from this
//!   map plus existing bundle/package/cache owners, evaluated against a typed
//!   ratchet baseline (`SizeBaseline.rs`) accepted only by `Ownership
//!   --AcceptSizeBaseline`, with authored relative allowances.
//!   `Check::Fn`/`Check::Validate` include its gate rows.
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

pub mod Manifest;

pub mod Model;

pub mod Ratchet;

pub mod Render;

pub mod Size;

#[cfg(test)]
mod Tests;
