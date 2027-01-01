//! # Inventory::Fork::Query: The query the API answers, filtered to live forks.
//!
//! ## Contract
//!
//! - `Const`: The query the API answers, filtered to live forks.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Fork`; the parent module owns the shared contract.

/// The query the API answers, filtered to live forks.
pub const Const: &str =
	".[] | select(.fork == true and .archived == false) | .name";
