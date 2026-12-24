//! # Derive::Transport::Extract::Entry: the public transport source table readers.
//!
//! ## Contract
//!
//! - `Handlers`: read the HandlerRegistry rows.
//! - `Reverse`: read the generated reverse route rows through OXC.
//! - `WaterRpc`: read the generated Water RPC tables.
//! - `WaterRoute`: read the generated Water route rows.
//! - `VineShapes`: read the Vine RPC handler shapes.
//! - `ProtoShapes`: read the `rpc <Shape>(` names of the generated proto.
//! - `ChannelServer`: read the Mountain ChannelServer `CHANNELS` pairs.
//!
//! ## Limits
//!
//! - Each reader refuses an unreadable, unparseable or malformed source with
//!   `Enum::Manifest` naming the file.
//!
//! Because: the transport derivation reads every source table through one
//! named entry point per table.

pub mod ChannelServer;

pub mod Handlers;

pub mod ProtoShapes;

pub mod Reverse;

pub mod VineShapes;

pub mod WaterRpc;

pub mod WaterRoute;
