//! # Derive::DTO::Contract: the DTO manifest path constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Classification_Path`, `Family_Manifest_Path`,
//!   `Mountain_Source_Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Contract/Classification_Path.rs"]
pub mod Classification_Path;

#[path = "Contract/Family_Manifest_Path.rs"]
pub mod Family_Manifest_Path;

#[path = "Contract/Mountain_Source_Root.rs"]
pub mod Mountain_Source_Root;
