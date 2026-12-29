//! # Registry::Ledger::Finding: one report-mode overlap finding in the generation-ledger view
//!
//! ## Contract
//!
//! - `Struct`: one report-mode overlap finding of the `Land.Generation/1`
//!   ledger.
//!
//! ## Limits
//!
//! - A view row only; `Registry::Findings()` owns the source table.

/// One report-mode overlap finding of the generation-ledger view.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// Stable finding id.
	pub ID:String,

	/// Finding mode; only `Report` is accepted.
	pub Mode:String,

	/// The finding detail.
	pub Detail:String,

	/// The generator ids that write the overlapping trees.
	pub Writers:Vec<String>,
}
