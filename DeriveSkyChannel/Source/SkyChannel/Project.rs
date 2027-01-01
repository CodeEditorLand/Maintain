//! # DeriveSkyChannel::SkyChannel::Project: the channel records
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Channel.Sky/0"` these values are
//!   written against.
//! - Declares the record children `Channel`, `Emit` and `Listen`.
//!
//! ## Limits
//!
//! - Does not read or parse a source; `Extract` owns the parse.
//! - Does not decide whether a channel is healthy; a missing listener is a
//!   warning the consumer prints.

#[path = "Project/Channel.rs"]
pub mod Channel;

#[path = "Project/Emit.rs"]
pub mod Emit;

#[path = "Project/Listen.rs"]
pub mod Listen;

/// The record schema these values are written against.
pub const Schema: &str = "Land.Channel.Sky/0";
