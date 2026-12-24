//! # Codegen::Output: the generated manifests and mirrors over the tree
//!
//! ## Contract
//!
//! - `Schema index`: declares the output children `Eliminated`, `Tier` and
//!   `Transport`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: these modules form or render generated text that the write stage
//! compares and stamps.
//!
//! Schema index: `Output` declares the generated manifest and mirror modules.

pub mod Eliminated;

pub mod Tier;

pub mod Transport;
