//! # Gate::Generation::Discover::Generation_Read: Read and parse the generation ledger below `LandRoot`.
//!
//! ## Contract
//!
//! - `Fn`: Read and parse the generation ledger below `LandRoot`.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Generation::Discover`; the parent module owns the
//!   shared contract.

/// Read and parse the generation ledger below `LandRoot`.
pub fn Fn(
	LandRoot:&Path,
) -> Result<crate::Gate::Generation::Model::Generation_Ledger::Struct, String> {

	let At = LandRoot.join("Element/Maintain/Model/Generation.json");

	serde_json::from_str(&std::fs::read_to_string(&At).map_err(|Each| {
		format!("generation ledger {}: {Each}", At.display())
	})?)
	.map_err(|Each| format!("generation ledger {}: {Each}", At.display()))
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
