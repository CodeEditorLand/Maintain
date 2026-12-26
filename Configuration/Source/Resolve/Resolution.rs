//! # Resolve::Resolution: the mechanism a service is resolved by
//!
//! ## Contract
//!
//! - `Struct`: the mechanism a service is resolved by, as the fact declares it:
//!   `Mechanism`, `Module`, `Key` and `Evidence`.
//!
//! ## Limits
//!
//! - A plain data shape; parsed only, never used in ranking.

/// The mechanism a service is resolved by, as the fact declares it.
#[derive(Debug, Deserialize)]
pub struct Struct {

	/// How the container resolves the service.
	pub Mechanism:String,

	/// The module the resolution is declared in; empty when absent.
	#[serde(default)]
	pub Module:String,

	/// The key the resolution is registered under; empty when absent.
	#[serde(default)]
	pub Key:String,

	/// The evidence the producer recorded for the resolution; empty when
	/// absent.
	#[serde(default)]
	pub Evidence:String,
}

use serde::Deserialize;
