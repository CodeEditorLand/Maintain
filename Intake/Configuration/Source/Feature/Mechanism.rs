//! # Feature::Mechanism: the transitive closure over the mechanism graph
//!
//! ## Contract
//!
//! - `Resolve::Fn`, `Closure::Fn`: the transitive closure of a feature request,
//!   sorted and deduplicated.
//!
//! ## Limits
//!
//! - One category router of `Feature`; each leaf owns one function.

pub mod Closure;

pub mod Resolve;
