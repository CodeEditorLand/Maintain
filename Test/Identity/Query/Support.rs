//! # Test::Identity::Query::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Environment`, `Record`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Environment.rs"]
pub mod Environment;

#[path = "Support/Record.rs"]
pub mod Record;
