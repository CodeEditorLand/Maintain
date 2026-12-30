//! # DeriveDTO::DTO::Derive: the DTO derivation entry points
//!
//! ## Contract
//!
//! - `Schema index`: declares `Read`, `Surface`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Derive/Read.rs"]
pub mod Read;

#[path = "Derive/Surface.rs"]
pub mod Surface;
