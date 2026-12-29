//! # Codegen::Sync::Registry::SkyEvent::Constants: the Sky event mirror source, destination and macro constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Destination`, `Macro` and `Source`; owns no
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the Sky event mirror constants.

pub mod Destination;

pub mod Macro;

pub mod Source;
