//! # Build::Pipeline::Maintenance: verification checkpoint retirement, prune
//! and invalidation helpers
//!
//! ## Contract
//!
//! - `Retired_Checkpoint_Row::Fn`: whether a verification-ledger entry is a
//!   retired regenerate checkpoint row.
//! - `Prune_Verification::Fn` and `Invalidate_Verification::Fn`:
//!   prune/invalidate stale verification entries.
//! - `Maintain_Verification::Fn`, `Selection_Impact::Fn` and
//!   `Report_Observability::Fn`: execution/report helpers.
//!
//! ## Limits
//!
//! - Barrel only: no items, no `pub use` re-exports.

pub mod Retired_Checkpoint_Row;

pub mod Prune_Verification;

pub mod Invalidate_Verification;

pub mod Maintain_Verification;

pub mod Selection_Impact;

pub mod Report_Observability;
