//! # Inventory::Fork::PerPage: How many repositories one page holds.
//!
//! ## Contract
//!
//! - `Const`: How many repositories one page holds.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Fork`; the parent module owns the shared contract.

/// How many repositories one page holds.
pub const Const: usize = 100;
