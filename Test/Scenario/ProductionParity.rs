//! # Test::Scenario::ProductionParity: production parity environment, binding and manifest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Builds_And_Validates_The_Conformance_Environment`,
//!   `Builds_And_Validates_The_Parity_Environment`,
//!   `Composes_The_Conformance_Child_Environment`,
//!   `Evaluates_ProductionParity_Binding`, `Resolves_Versioned_Prettier_Manifest`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "ProductionParity/Builds_And_Validates_The_Conformance_Environment.rs"]
pub mod Builds_And_Validates_The_Conformance_Environment;

#[path = "ProductionParity/Builds_And_Validates_The_Parity_Environment.rs"]
pub mod Builds_And_Validates_The_Parity_Environment;

#[path = "ProductionParity/Composes_The_Conformance_Child_Environment.rs"]
pub mod Composes_The_Conformance_Child_Environment;

#[path = "ProductionParity/Evaluates_ProductionParity_Binding.rs"]
pub mod Evaluates_ProductionParity_Binding;

#[path = "ProductionParity/Resolves_Versioned_Prettier_Manifest.rs"]
pub mod Resolves_Versioned_Prettier_Manifest;
