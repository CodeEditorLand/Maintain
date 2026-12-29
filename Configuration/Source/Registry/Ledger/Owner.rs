//! # Registry::Ledger::Owner: one owner row in the generation-ledger view
//!
//! ## Contract
//!
//! - `Struct`: one owner row of the `Land.Generation/1` ledger (`Name`, `Root`,
//!   `Provides`).
//!
//! ## Limits
//!
//! - A view row only; `Registry::Owners()` owns the source table.

/// One owner row of the generation-ledger view.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// Owner name (`Maintain`, `Water`, `Exchange`, `Common`).
	pub Name:String,

	/// Owner root relative to the Land root (`Element/<Name>`).
	pub Root:String,

	/// Capabilities the owner provides.
	pub Provides:Vec<String>,
}
