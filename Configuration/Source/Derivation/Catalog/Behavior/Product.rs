//! # Derivation::Catalog::Behavior::Product: Product catalog behavior adapters
//!
//! ## Contract
//!
//! - Declares the behavior rows in this category; each leaf owns one adapter row.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod SelfSolution;

pub mod Functionality;

pub mod GroveAPIBridge;

pub mod SourceInventory;
