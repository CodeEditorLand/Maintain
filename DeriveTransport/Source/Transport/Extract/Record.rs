//! # DeriveTransport::Transport::Extract::Record: the transport source table row records.
//!
//! ## Contract
//!
//! - `Handler`: one HandlerRegistry row.
//! - `RPCRow`: one generated RPC handler, method, dispatch or gap row.
//! - `Protocol`: the derived ExtHostRPC protocol tables.
//! - `RouteRow`: one Common Domain Route row.
//!
//! ## Limits
//!
//! - These are the parsed row shapes only; `DeriveTransport::Transport::Extract::Entry`
//!   owns the reads.
//!
//! Because: the extraction and the transport derivation share one row shape per
//! source table instead of restating the field names.

#[path = "Record/Handler.rs"]
pub mod Handler;

#[path = "Record/RouteRow.rs"]
pub mod RouteRow;

#[path = "Record/RPCRow.rs"]
pub mod RPCRow;

#[path = "Record/Protocol.rs"]
pub mod Protocol;
