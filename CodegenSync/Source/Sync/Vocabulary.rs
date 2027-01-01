//! # CodegenSync::Sync::Vocabulary: the define, handler, discard and wire-owner vocabulary mirrors
//!
//! ## Contract
//!
//! - `Schema index`: declares the vocabulary artefact children `Define`,
//!   `Discard`, `Handler` and `WireOwner`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Vocabulary` declares the vocabulary artefact mirrors.

pub mod Define;

pub mod Discard;

pub mod Handler;

pub mod WireOwner;
