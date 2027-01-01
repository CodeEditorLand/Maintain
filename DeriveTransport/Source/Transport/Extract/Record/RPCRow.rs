//! # DeriveTransport::Transport::Extract::Record::RPCRow: One generated RPC handler, method, dispatch or gap row.
//!
//! ## Contract
//!
//! - `RecordRPCRow`: one generated RPC handler, method, dispatch or gap row.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Record`; the parent
//!   module owns the shared contract.

/// One generated RPC handler, method, dispatch or gap row.
#[derive(Debug, Clone, Default)]
pub struct RecordRPCRow {
	/// The exact surface name.
	pub Surface: String,

	/// The shape segment.
	pub Shape: String,

	/// The method name, when the table carries one.
	pub Method: String,

	/// The gap reason, when the table carries one.
	pub Reason: String,
}
