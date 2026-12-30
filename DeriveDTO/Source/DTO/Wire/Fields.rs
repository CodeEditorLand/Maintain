//! # DeriveDTO::DTO::Wire::Fields: the DTO wire and Rust field views
//!
//! ## Contract
//!
//! - `Schema index`: declares `Rust_Fields`, `Rust_Variants`, `Wire_Fields`,
//!   `Wire_Variants`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Fields/Rust_Fields.rs"]
pub mod Rust_Fields;

#[path = "Fields/Rust_Variants.rs"]
pub mod Rust_Variants;

#[path = "Fields/Wire_Fields.rs"]
pub mod Wire_Fields;

#[path = "Fields/Wire_Variants.rs"]
pub mod Wire_Variants;
