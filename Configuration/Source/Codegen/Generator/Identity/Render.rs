//! # Codegen::Generator::Identity::Render: render the typed identity constants
//!
//! ## Contract
//!
//! - `Schema index`: declares the public `Render` and its `Constant`, `Pretty`
//!   and `Rust` helpers; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Render` declares the Identity render helpers.

pub mod Constant;

pub mod Pretty;

pub mod Render;

pub mod Rust;
