//! # Test::Identity::Capture::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Captured`, `Environment`, `InventoryOf`,
//!   `Package`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Captured.rs"]
pub mod Captured;

#[path = "Support/Environment.rs"]
pub mod Environment;

#[path = "Support/InventoryOf.rs"]
pub mod InventoryOf;

#[path = "Support/Package.rs"]
pub mod Package;
