//! # Test::RelayTable::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Read`, `Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Read.rs"]
pub mod Read;

#[path = "Support/Root.rs"]
pub mod Root;
