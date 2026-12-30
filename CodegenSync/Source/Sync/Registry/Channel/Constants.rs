//! # CodegenSync::Sync::Registry::Channel::Constants: the channel mirror source, destination and macro constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `Aliases`, `Compact`, `Destination`, `Macro`,
//!   `Source`, `Startup` and `Table`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the channel mirror constants.

pub mod Aliases;

pub mod Compact;

pub mod Destination;

pub mod Macro;

pub mod Source;

pub mod Startup;

pub mod Table;
