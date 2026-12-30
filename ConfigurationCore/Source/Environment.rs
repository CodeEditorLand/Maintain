//! # ConfigurationCore::Environment: the inventory of environment variables
//!
//! ## Contract
//!
//! - `Schema index`: declares `Info` (one declared variable) and `Inventory`
//!   (the variables grouped by the layer that reads them).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Info` owns the record and
//!   `Inventory` owns the per-layer maps.
//! - Does not check that a variable the build reads is declared here.
//!
//! Schema index: `Environment` declares the variable inventory.

pub mod Info;

pub mod Inventory;
