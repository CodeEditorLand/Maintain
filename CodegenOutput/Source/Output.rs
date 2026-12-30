//! # Generator::Codegen::Output: the generated manifests and mirrors over the tree
//!
//! ## Contract
//!
//! - `Schema index`: declares the output children `Batch`, `Prune`, `Tier` and
//!   `Transport`; owns no definition.
//! - The codegen write stage (`Eliminated`) lives in the lower `Generator`
//!   crate's `Generator::Codegen::Output`; consumers import it through
//!   `::Generator::Codegen::Output::Eliminated`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: these modules form or render generated text that the write stage
//! in `Generator::Codegen::Output::Eliminated` compares and stamps.
//!
//! Schema index: `Output` declares the generated manifest and mirror modules.

pub mod Batch;

pub mod Prune;

pub mod Tier;

pub mod Transport;
