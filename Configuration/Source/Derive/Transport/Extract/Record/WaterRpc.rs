//! # Derive::Transport::Extract::Record::WaterRpc: The generated Water RPC tables.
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
	pub Handlers:Vec<RpcRow>,

	/// The `ExtHostRPC/<Shape>/$<method>` method rows.
	pub Methods:Vec<RpcRow>,

	/// The `MainThread*Shape` dispatch rows.
	pub Dispatch:Vec<RpcRow>,

	/// The `MainThread*Shape` gap rows.
	pub Gaps:Vec<RpcRow>,
}

use crate::Derive::Transport::Extract::Record::RpcRow::Struct as RpcRow;
