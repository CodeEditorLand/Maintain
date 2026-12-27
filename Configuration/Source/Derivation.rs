//! # Derivation: typed compile-time domains on the shared Hosted engine
//!
//! ## Contract
//!
//! - Declares the Maintain-owned `Hosted::Derivation::Domain` adapters:
//!   `FactKeys`, `KnowledgeDce`, `ServiceGraph` and `RestFacts`, plus the
//!   `Catalog` of every domain registered with the shared engine.
//! - Every adapter is a thin typed contract over the single domain
//!   implementation (`Derive::FactKeys::Compute`, `KnowledgeDce::Run`,
//!   `ServiceGraph::Derive`); no adapter re-implements parsing, joining or
//!   rendering.
//! - `MUST` keep `Derive` pure and writes in `Artifacts`; `Machine::Emit` owns
//!   the write-if-changed step.
//! - `Catalog::All()` is the one registry validators and generators iterate;
//!   adding a new derivation means adding its adapter and one catalog row.
//!
//! ## Limits
//!
//! - Domains owned by other modules register themselves through their own
//!   adapter type; this file never owns their parsing or policy.
//! - The generic engine lives below Elements in `Hosted::Derivation`.

pub mod Catalog;

pub mod FactKeys;

pub mod KnowledgeDce;

pub mod RestFacts;

pub mod ServiceGraph;
