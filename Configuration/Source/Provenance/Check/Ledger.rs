//! # Provenance::Check::Ledger: per-row artifact coverage classification over the generation ledger
//!
//! ## Contract
//!
//! - `Coverage(Root)`: classify every non-retired ledger row as
//!   certificate-covered, gate-covered, directive-only or uncovered; read-only,
//!   returns a message when the generation ledger cannot be read.
//! - `Coverage_From(Root, &Ledger)`: the same classification over an explicit
//!   typed ledger view (`Registry::Ledger::RegistryLedgerRow`); uncovered rows
//!   are sorted and deduplicated in deterministic `(ID, Kind, Path)` order.
//!
//! ## Limits
//!
//! - Classification only; the coverage shape and measurement stay in
//!   `Provenance::Check::Model::Coverage`.

pub mod Coverage;

pub mod Coverage_From;
