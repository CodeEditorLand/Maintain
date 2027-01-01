//! # Gate::Generation::Discover: Discover category
//!
//! ## Contract
//!
//! - Category router: declares the leaves of `Discover`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub(in crate::Gate) mod Generation_Discovered;

pub(in crate::Gate) mod Generation_Root;

pub(in crate::Gate) mod Generation_Discover;

pub(in crate::Gate) mod Discover_Generation_Kind;
