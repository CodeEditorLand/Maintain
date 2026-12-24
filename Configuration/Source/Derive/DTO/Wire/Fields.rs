//! # Derive::DTO::Wire::Fields: the DTO wire and Rust field views
//!
//! ## Contract
//!
//! - `Schema index`: declares `Rust_Fields`, `Rust_Variants`, `Wire_Fields`, `Wire_Variants`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Rust_Fields;

pub mod Rust_Variants;

pub mod Wire_Fields;

pub mod Wire_Variants;
