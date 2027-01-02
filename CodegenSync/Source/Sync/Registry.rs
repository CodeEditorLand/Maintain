//! # CodegenSync::Sync::Registry: the IPC channel, event and route mirrors
//!
//! ## Contract
//!
//! - `Schema index`: declares the carrier and channel/event artefact children
//!   `Carrier`, `Channel`, `ChannelEvent`, `Route`, `SkyChannel` and
//!   `SkyEvent`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Registry` declares the channel and event artefact mirrors.

pub mod Carrier;

pub mod Channel;

pub mod ChannelEvent;

pub mod SkyChannel;

pub mod SkyEvent;
