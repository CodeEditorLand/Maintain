//! # DeriveTransport::Transport::Extract::Record::Protocol: The derived ExtHostRPC protocol tables
//!
//! ## Contract
//!
//! - `RecordProtocol`: the derived handler, method, dispatch and gap RPC rows
//!   read from the typed `Store::Derived::Kind::Protocol` rows.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Record`; the parent
//!   module owns the shared contract.

/// The derived ExtHostRPC protocol tables.
#[derive(Debug, Clone, Default)]
pub struct RecordProtocol {
	/// The `ExtHostRPC/<Shape>` handler rows.
	pub Handlers: Vec<RPCRow>,

	/// The `ExtHostRPC/<Shape>/$<method>` method rows.
	pub Methods: Vec<RPCRow>,

	/// The `MainThread*Shape` dispatch rows.
	pub Dispatch: Vec<RPCRow>,

	/// The `MainThread*Shape` gap rows.
	pub Gaps: Vec<RPCRow>,
}

use crate::Transport::Extract::Record::RPCRow::RecordRPCRow as RPCRow;
