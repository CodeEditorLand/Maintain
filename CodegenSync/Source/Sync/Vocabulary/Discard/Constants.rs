//! # CodegenSync::Sync::Vocabulary::Discard::Constants: the discard vocabulary source, destination and producer constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Destination`, `Producer` and `Source`; owns no
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the discard vocabulary constants.

pub mod Destination;

pub mod Producer;

pub mod Source;
