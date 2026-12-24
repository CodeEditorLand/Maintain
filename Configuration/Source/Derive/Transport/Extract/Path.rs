//! # Derive::Transport::Extract::Path: the source table locations the transport extraction reads.
//!
//! ## Contract
//!
//! - `HandlerRegistry`: the HandlerRegistry table relative to the Land root.
//! - `Reverse`: the generated reverse route table relative to the Land root.
//! - `WaterRpc`: the generated Water RPC table relative to the Land root.
//! - `WaterRoute`: the generated Water route table relative to the Land root.
//! - `VineRpc`: the generated Vine RPC table relative to the Land root.
//! - `VineProto`: the generated Vine proto relative to the Land root.
//! - `ChannelServer`: the Mountain ChannelServer registry relative to the Land
//!   root.
//!
//! ## Limits
//!
//! - Holds locations only; `Derive::Transport::Extract::Entry` owns the reads.
//!
//! Because: the generated tables are one authored inventory shared by the
//! extraction and its parity checks.

#[path = "Path/ChannelServer.rs"]
pub mod ChannelServer;

#[path = "Path/HandlerRegistry.rs"]
pub mod HandlerRegistry;

#[path = "Path/Reverse.rs"]
pub mod Reverse;

#[path = "Path/VineProto.rs"]
pub mod VineProto;

#[path = "Path/VineRpc.rs"]
pub mod VineRpc;

#[path = "Path/WaterRoute.rs"]
pub mod WaterRoute;

#[path = "Path/WaterRpc.rs"]
pub mod WaterRpc;
