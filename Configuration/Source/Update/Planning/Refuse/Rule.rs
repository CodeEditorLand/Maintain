//! # Update::Planning::Refuse::Rule: Rule leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Permits`, `Rejected`, `Unreadable`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Permits;

pub mod Rejected;

pub mod Unreadable;
