//! # DeriveTransport::Transport::Extract::Entry: the public transport source table readers.
//!
//! ## Contract
//!
//! - `Handlers`: read the HandlerRegistry rows.
//! - `Reverse`: read the generated reverse route rows through OXC.
//! - `Protocol`: read the derived ExtHostRPC protocol rows from the store.
//! - `CommonRoute`: read the Common Domain Route preset, profile and overlay
//!   rows.
//! - `ChannelServer`: read the Mountain ChannelServer `CHANNELS` pairs.
//!
//! ## Limits
//!
//! - Each reader refuses an unreadable, unparseable or malformed source with
//!   `Enum::Manifest` naming the file.
//!
//! Because: the transport derivation reads every source table through one
//! named entry point per table.

#[path = "Entry/ChannelServer.rs"]
pub mod ChannelServer;

#[path = "Entry/CommonRoute.rs"]
pub mod CommonRoute;

#[path = "Entry/Handlers.rs"]
pub mod Handlers;

#[path = "Entry/Protocol.rs"]
pub mod Protocol;

#[path = "Entry/Reverse.rs"]
pub mod Reverse;
