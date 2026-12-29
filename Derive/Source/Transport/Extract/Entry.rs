//! # Derive::Transport::Extract::Entry: the public transport source table readers.
//!
//! ## Contract
//!
//! - `Handlers`: read the HandlerRegistry rows.
//! - `Reverse`: read the generated reverse route rows through OXC.
//! - `WaterRPC`: read the generated Water RPC tables.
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

#[path = "Entry/ChannelServer.rs"]
pub mod ChannelServer;

#[path = "Entry/Handlers.rs"]
pub mod Handlers;

#[path = "Entry/ProtoShapes.rs"]
pub mod ProtoShapes;

#[path = "Entry/Reverse.rs"]
pub mod Reverse;

#[path = "Entry/VineShapes.rs"]
pub mod VineShapes;

#[path = "Entry/WaterRPC.rs"]
pub mod WaterRPC;

#[path = "Entry/WaterRoute.rs"]
pub mod WaterRoute;
