//! # Gate::Generation::Model::Generation_Owner: One owner row in `Element/Maintain/Model/Generation.json`.
//!
//! ## Contract
//!
//! - `Struct`: One owner row in `Element/Maintain/Model/Generation.json`.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Model`; the parent module owns the shared
//!   contract.

/// One owner row in `Element/Maintain/Model/Generation.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct Struct {

	/// Owner name (`Maintain`, `Water`, `Exchange`, `Common`).
	pub Name:String,

	/// Owner root relative to the Land root (`Element/<Name>`).
	pub Root:String,

	/// Capabilities the owner provides.
	pub Provides:Vec<String>,
}

use serde::Deserialize;
