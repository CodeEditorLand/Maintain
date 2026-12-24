//! # Codegen::Generator::Identity::Decode: resolve the typed identity from one product document
//!
//! ## Contract
//!
//! - `Schema index`: declares the public `Resolve` and its private `Required`
//!   and `Optional` field readers; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Decode` declares the Identity document readers.

mod Optional;

mod Required;

pub mod Resolve;
