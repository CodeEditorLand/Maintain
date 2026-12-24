//! # Test::Oracle::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Member`, `Named`, `Read`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Member.rs"]
pub mod Member;

#[path = "Support/Named.rs"]
pub mod Named;

#[path = "Support/Read.rs"]
pub mod Read;
