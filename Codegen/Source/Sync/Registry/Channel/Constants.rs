//! # Codegen::Sync::Registry::Channel::Constants: the channel mirror source, destination and macro constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Aliases`, `Destination`, `Macro` and `Source`;
//!   owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the channel mirror constants.

pub mod Aliases;

pub mod Destination;

pub mod Macro;

pub mod Source;
