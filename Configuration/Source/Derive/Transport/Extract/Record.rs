//! # Derive::Transport::Extract::Record: the transport source table row records.
//!
//! ## Contract
//!
//! - `Handler`: one HandlerRegistry row.
//! - `Registry`: the HandlerRegistry document.
//! - `Reverse`: one reverse route row.
//! - `RpcRow`: one generated RPC handler, method, dispatch or gap row.
//! - `WaterRpc`: the generated Water RPC tables.
//! - `RouteRow`: one generated Water route row.
//! - `ReverseExtractor`: the reverse route selection pass.
//!
//! ## Limits
//!
//! - These are the parsed row shapes only; `Derive::Transport::Extract::Entry`
//!   owns the reads.
//!
//! Because: the extraction and the transport derivation share one row shape per
//! source table instead of restating the field names.

#[path = "Record/Handler.rs"]
pub mod Handler;

#[path = "Record/Registry.rs"]
pub mod Registry;

#[path = "Record/Reverse.rs"]
pub mod Reverse;

#[path = "Record/ReverseExtractor.rs"]
pub mod ReverseExtractor;

#[path = "Record/RouteRow.rs"]
pub mod RouteRow;

#[path = "Record/RpcRow.rs"]
pub mod RpcRow;

#[path = "Record/WaterRpc.rs"]
pub mod WaterRpc;
