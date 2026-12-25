//! # Documentation::Render::Aggregate: The workspace tree, which is every other tree's union and so runs alone.
//!
//! ## Contract
//!
//! - `Const`: The workspace tree, which is every other tree's union and so runs
//!   alone.
//!
//! ## Limits
//!
//! - One leaf of `Documentation::Render`; the parent module owns the shared
//!   contract.

/// The workspace tree, which is every other tree's union and so runs alone.
pub const Const:&str = "aggregate";
