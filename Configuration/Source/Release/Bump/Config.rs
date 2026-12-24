//! # Release::Bump::Config: Config leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Manifest`, `Name`, `Version`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Manifest;

pub mod Name;

pub mod Version;
