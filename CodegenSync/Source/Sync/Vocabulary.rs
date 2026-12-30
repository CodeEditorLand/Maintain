//! # CodegenSync::Sync::Vocabulary: the define, handler and discard vocabulary mirrors
//!
//! ## Contract
//!
//! - `Schema index`: declares the vocabulary artefact children `Define`,
//!   `Discard` and `Handler`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Vocabulary` declares the vocabulary artefact mirrors.

pub mod Define;

pub mod Discard;

pub mod Handler;
