//! # Script::Build::Clean::Paths: Paths leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Output`, `Rust`, `Scripts`, `Types`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Output;

pub mod Rust;

pub mod Scripts;

pub mod Types;
