//! # Test::Knowledge::Channel::Handler: Handler cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Handler_Registry_Resolves`,
//!   `Handler_Unresolved_Refused`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Handler/Handler_Registry_Resolves.rs"]
pub mod Handler_Registry_Resolves;

#[path = "Handler/Handler_Unresolved_Refused.rs"]
pub mod Handler_Unresolved_Refused;
