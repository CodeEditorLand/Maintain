//! # CodegenTier::Output: the tier table and Wind mirror
//!
//! ## Contract
//!
//! - `Schema index`: declares the output child `Tier`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Output` declares the tier generator module.

pub mod Tier;
