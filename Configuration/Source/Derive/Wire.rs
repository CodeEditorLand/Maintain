//! # Derive::Wire: wire, relay, reverse and transport projection contexts
//!
//! ## Contract
//!
//! - Declares the `Wire` children of `Derive`: `Channel`, `SkyChannel`,
//!   `Relay`, `Reverse` and `Transport`; each is read from `Derive/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the projection contexts.

#[path = "Channel.rs"]
pub mod Channel;

#[path = "SkyChannel.rs"]
pub mod SkyChannel;

#[path = "Relay.rs"]
pub mod Relay;

#[path = "Reverse.rs"]
pub mod Reverse;

#[path = "Transport.rs"]
pub mod Transport;
