//! # CodegenSync::Sync::Registry::ChannelEvent::Constants: the channel-event bridge source, macro, destination and template constants
//!
//! ## Contract
//!
//! - `Schema index`: declares `ChannelMacro`, `ChannelSource`, `Destination`,
//!   `SkyEventMacro`, `SkyEventSource`, `Template` and `TemplateSource`; owns
//!   no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Constants` declares the channel-event bridge constants.

pub mod ChannelMacro;

pub mod ChannelSource;

pub mod Destination;

pub mod SkyEventMacro;

pub mod SkyEventSource;

pub mod Template;

pub mod TemplateSource;
