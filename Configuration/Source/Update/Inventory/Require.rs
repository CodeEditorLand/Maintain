//! # Update::Inventory::Require: the tooling the update pass cannot work without
//!
//! ## Contract
//!
//! - `InventoryRequire`: the whole tooling inventory of Land: `Binaries` and
//!   `Packages`.
//! - `MUST` deserialize with `camelCase` keys and default each list to empty
//!   when absent (mechanism: `serde` attributes).
//! - Refuses a guessed version: a pinned package states its `Version` in the
//!   data (mechanism: `Package::RequirePackage::Version`).
//!
//! ## Limits
//!
//! - Owns only the inventory shape; `Binary`, `Kind`, `Package` and `Status`
//!   own the entries and their probes.
//! - Does not probe, install or read a file; those live under `Runtime` and the
//!   caller.

pub mod Binary;

pub mod Kind;

pub mod Package;

pub mod Status;

/// The whole tooling inventory of Land.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryRequire {
	/// Every program the update pass needs before it starts.
	#[serde(default)]
	pub Binaries: Vec<Binary::RequireBinary>,

	/// Every package the availability layer needs, at its pinned version.
	#[serde(default)]
	pub Packages: Vec<Package::RequirePackage>,
}

use serde::{Deserialize, Serialize};
