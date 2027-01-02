//! # Test::Validate::Validator: validator fixture tests and negative controls
//!
//! ## Contract
//!
//! - `Schema index`: declares `BBTree`, `Behavior`, `Contract`, `Dependency`,
//!   `Ownership`, `Provenance`, `Registry`, `Scan`, `Store`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Validator/BBTree.rs"]
pub mod BBTree;

#[path = "Validator/Behavior.rs"]
pub mod Behavior;

#[path = "Validator/Contract.rs"]
pub mod Contract;

#[path = "Validator/Dependency.rs"]
pub mod Dependency;

#[path = "Validator/Ownership.rs"]
pub mod Ownership;

#[path = "Validator/Provenance.rs"]
pub mod Provenance;

#[path = "Validator/Registry.rs"]
pub mod Registry;

#[path = "Validator/Scan.rs"]
pub mod Scan;

#[path = "Validator/Store.rs"]
pub mod Store;
