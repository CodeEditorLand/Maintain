//! # Gate::Generation::Model::Generation_Finding: One report-mode overlap finding in the generation ledger.
//!
//! ## Contract
//!
//! - `Struct`: One report-mode overlap finding in the generation ledger.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Model`; the parent module owns the shared
//!   contract.

/// One report-mode overlap finding in the generation ledger.
#[derive(Debug, Clone, Deserialize)]
pub struct Struct {

	/// Stable finding id.
	pub ID:String,

	/// Finding mode; only `Report` is accepted at this step.
	pub Mode:String,

	/// The finding detail.
	pub Detail:String,

	/// The generator ids that write the overlapping trees.
	pub Writers:Vec<String>,
}

use serde::Deserialize;
