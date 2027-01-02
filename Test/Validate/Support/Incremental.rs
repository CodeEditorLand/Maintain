//! # Test::Validate::Support::Incremental: incremental cache input and configuration constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Cache_Configuration`, `Cache_Inputs`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Incremental/Cache_Configuration.rs"]
pub mod Cache_Configuration;

#[path = "Incremental/Cache_Inputs.rs"]
pub mod Cache_Inputs;
