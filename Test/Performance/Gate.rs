//! # Test::Performance::Gate: regression gate cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Gate_Validates_Catalog_And_Fails_Only_On_Regression`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Gate/Gate_Validates_Catalog_And_Fails_Only_On_Regression.rs"]
pub mod Gate_Validates_Catalog_And_Fails_Only_On_Regression;
