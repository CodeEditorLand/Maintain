//! # CodegenSync::Sync::Vocabulary::Handler::Constants: the handler registry source, destination, vocabulary, channel and producer constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Channel`, `Destination`, `Producer`, `Source`
//!   and `Vocabulary`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the handler registry constants.

pub mod Channel;

pub mod Destination;

pub mod Producer;

pub mod Source;

pub mod Vocabulary;
