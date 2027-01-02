//! # Derivation::Catalog::Behavior::Policy: Policy catalog behavior adapters
//!
//! ## Contract
//!
//! - Declares the behavior rows in this category; each leaf owns one adapter row.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod DecisionPolicy;

pub mod StateAuthority;

pub mod Ownership;

pub mod WorkspaceTopology;
