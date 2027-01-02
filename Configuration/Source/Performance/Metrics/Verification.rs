//! # Performance::Metrics::Verification: verification rows, shard roots/provenance and certificate outcomes
//!
//! ## Contract
//!
//! - `Schema index`: declares `Certificate_Outcome`, `Outcome_Stage`, `Row`,
//!   `Shard_Provenance`, `Shard_Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Certificate_Outcome;

pub mod Outcome_Stage;

pub mod Row;

pub mod Shard_Provenance;

pub mod Shard_Root;
