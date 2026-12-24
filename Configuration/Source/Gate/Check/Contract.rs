//! # Gate::Check::Contract: Contract category router
//!
//! ## Contract
//!
//! - Declares the `Contract` categories `RoundTrip` (cfg, assembly,
//!   connective, cell, activation, build and report-word round trips),
//!   `Reports` (store emit, error lines, declarations and composite purity);
//!   each category router declares its children from `Contract/<Child>.rs`.
//! - Restricted re-export contract: `pub(in crate::Gate) use RoundTrip::*;`,
//!   `pub(in crate::Gate) use Reports::*;` preserve every old path
//!   `Contract::<Child>` at the original visibility inside `crate::Gate`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

mod RoundTrip;

mod Reports;

pub(in crate::Gate) use RoundTrip::*;

pub(in crate::Gate) use Reports::*;
