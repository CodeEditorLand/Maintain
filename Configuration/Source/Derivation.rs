//! # Derivation: typed compile-time domains on the shared Hosted engine
//!
//! ## Contract
//!
//! - Declares the Maintain-owned `Hosted::Derivation::Domain` adapters:
//!   `FactKeys`, `KnowledgeDCE`, `ServiceGraph`, `RestFacts`, `Conformance`,
//!   `ReactorDescriptors`, `Functionality`, `GroveAPIBridge`, `SourceInventory`
//!   and `TestBuild`, plus the `Catalog` of every domain registered with the shared engine. The
//!   `Maintain.Codegen.DTO` domain lives in the lower `Codegen` crate's
//!   `Derivation::DTO`.
//! - Every adapter is a thin typed contract over the single domain
//!   implementation (`DeriveFactKeys::FactKeys::Compute`, `KnowledgeDCE::Run`,
//!   `ServiceGraph::Derive`); no adapter re-implements parsing, joining or
//!   rendering.
//! - `MUST` keep `Derive` pure and writes in `Artifacts`; `Machine::Emit` owns
//!   the write-if-changed step.
//! - `Catalog::All()` is the one registry validators and generators iterate;
//!   adding a new derivation means adding its adapter and one catalog row.
//! - `Session` (behind the `Reactor` Cargo feature) is the single-owner
//!   completion session over the shared catalog machine: typed Derive/Emit/
//!   Check requests, single-flight per `(Kind, ID, Root)`, bounded in-flight
//!   permits, total timeout, cancellation, stale-generation rejection, bounded
//!   outcome ledger and `Latest<Arc<Snapshot>>` observation.
//!
//! - `CargoTable` is the one typed Cargo/feature/test-target table derived from
//!   workspace Cargo metadata plus `SourceInventory` crate facts; consumers
//!   read it instead of parsing `Cargo.toml` or hand-listing test targets.
//!
//! ## Limits
//!
//! - Domains owned by other modules register themselves through their own
//!   adapter type; this file never owns their parsing or policy.
//! - The generic engine lives below Elements in `Hosted::Derivation`.

pub mod CargoTable;

pub mod Catalog;

pub mod Functionality;

pub mod GroveAPIBridge;

pub mod KnowledgeDCE;

pub mod ReactorDescriptors;

pub mod RestFacts;

#[cfg(feature = "Reactor")]
pub mod Session;

pub mod ServiceGraph;

pub mod SourceInventory;

pub mod TestBuild;
