//! # CodegenContract::Generator::DTO::Alias: the Mountain alias module tree
//!
//! ## Contract
//!
//! - `Schema index`: declares `Node`, `Insert` and `Tokens`; owns no
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Alias` declares the Mountain alias tree helpers.

pub mod Insert;

pub mod Node;

pub mod Tokens;
