//! # Build::Coordinator::Session::Owner::View: published view and ledger bookkeeping
//!
//! ## Contract
//!
//! - `Publish`: rebuilds the immutable `Snapshot` and publishes it through
//!   `Latest`.
//! - `Record`: appends one row to the bounded outcome ledger.
//! - `Stale_Completion`: records a completion that no live run or live generation
//!   owns as `Stale`, counts it and publishes.
//!
//! ## Limits
//!
//! - Every transition calls `Publish`; no reader sees partial state.

pub mod Publish;

pub mod Record;

pub mod Stale_Completion;
