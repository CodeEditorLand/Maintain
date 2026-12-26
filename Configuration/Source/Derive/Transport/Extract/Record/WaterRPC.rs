//! # Derive::Transport::Extract::Record::WaterRPC: The generated Water RPC tables.
//!
//! ## Contract
//!
//! - `Struct`: the generated Water RPC tables.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Record`; the parent module owns
//!   the shared contract.

/// The generated Water RPC tables.
#[derive(Debug, Clone, Default)]
pub struct Struct {

	/// The `ExtHostRPC/<Shape>` handler rows.
	pub Handlers:Vec<RPCRow>,

	/// The `ExtHostRPC/<Shape>/$<method>` method rows.
	pub Methods:Vec<RPCRow>,

	/// The `MainThread*Shape` dispatch rows.
	pub Dispatch:Vec<RPCRow>,

	/// The `MainThread*Shape` gap rows.
	pub Gaps:Vec<RPCRow>,
}

use crate::Derive::Transport::Extract::Record::RPCRow::Struct as RPCRow;
