//! # Console::Dispatch::VSCode::ChannelRows: ChannelRows category router
//!
//! ## Contract
//!
//! - Declares the `ChannelRows` children of `Console::Dispatch::VSCode`:
//!   `Channels`, `Channel`, `Proxies`, `Proxy`; each is read from
//!   `VSCode/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Channels.rs"]
pub mod Channels;

#[path = "Channel.rs"]
pub mod Channel;

#[path = "Proxies.rs"]
pub mod Proxies;

#[path = "Proxy.rs"]
pub mod Proxy;
