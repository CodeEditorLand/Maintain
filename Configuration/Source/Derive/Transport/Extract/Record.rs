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

pub mod Handler;

pub mod Registry;

pub mod Reverse;

pub mod ReverseExtractor;

pub mod RouteRow;

pub mod RpcRow;

pub mod WaterRpc;
