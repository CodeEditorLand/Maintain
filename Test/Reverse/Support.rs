//! # Test::Reverse::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Check`, `Read`, `Root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Check.rs"]
pub mod Check;

#[path = "Support/Read.rs"]
pub mod Read;

#[path = "Support/Root.rs"]
pub mod Root;
