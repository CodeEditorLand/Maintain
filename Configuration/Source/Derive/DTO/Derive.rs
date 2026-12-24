//! # Derive::DTO::Derive: the DTO derivation entry points
//!
//! ## Contract
//!
//! - `Schema index`: declares `Read`, `Surface`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Read;

pub mod Surface;
