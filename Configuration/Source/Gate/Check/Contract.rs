//! # Gate::Check::Contract: Contract category router
//!
//! ## Contract
//!
//! - Declares the `Contract` categories `RoundTrip` (cfg, assembly, connective,
//!   cell, activation, build and report-word round trips), `Reports` (store
//!   emit, error lines, declarations and composite purity); each category
//!   router declares its children from `Contract/<Child>.rs`.
//! - `RoundTrip` and `Reports`: restricted `pub(in crate::Gate)` category
//!   routers; callers inside `crate::Gate` use
//!   `Gate::Check::Contract::RoundTrip::<Child>` and
//!   `Gate::Check::Contract::Reports::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.
//! - No re-export facade: every caller uses the path-qualified leaf module.

pub(in crate::Gate) mod RoundTrip;

pub(in crate::Gate) mod Reports;
