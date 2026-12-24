//! # Codegen::Sync::Registry: the IPC channel, event and route mirrors
//!
//! ## Contract
//!
//! - `Schema index`: declares the channel and event artefact children
//!   `Channel`, `ChannelEvent`, `Route`, `SkyChannel`, `SkyEvent` and `Stub`;
//!   owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Registry` declares the channel and event artefact mirrors.

pub mod Channel;

pub mod ChannelEvent;

pub mod Route;

pub mod SkyChannel;

pub mod SkyEvent;

pub mod Stub;
