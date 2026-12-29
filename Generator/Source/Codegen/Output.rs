//! # Codegen::Output: the codegen write stage over the tree
//!
//! ## Contract
//!
//! - `Schema index`: declares the output child `Eliminated`; owns no
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns its own contract.
//!
//! Because: this module forms and validates generated text that the write
//! stage compares and stamps.
//!
//! Schema index: `Output` declares the generated-text write stage module.

pub mod Eliminated;
