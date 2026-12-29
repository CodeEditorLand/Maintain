//! # ContributionGraph: the store-backed contribution table rows for fingerprinting
//!
//! ## Contract
//!
//! - `Facts::Store_Rows`: canonical bytes of the store-backed contribution
//!   tables read from `Target/Knowledge.redb`, shared by Maintain's
//!   `ContributionGraph::Facts::Fn`, `ContributionGraph::Derive` and
//!   `Provenance::Digest`.
//! - `MUST` stay Maintain-free and read the typed store tables only.
//!
//! ## Limits
//!
//! - Fingerprinting helper only; Maintain's `ContributionGraph` owns the
//!   derivation, compute, liveness and gate.

pub mod Facts;
