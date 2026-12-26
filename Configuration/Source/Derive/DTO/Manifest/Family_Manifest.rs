//! # Derive::DTO::Manifest::Family_Manifest: The Common family manifest.
//!
//! ## Contract
//!
//! - `Struct`: The Common family manifest.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// The Common family manifest.
#[derive(Debug, Clone, Deserialize)]
pub struct Struct {

	/// Manifest schema version.
	pub Schema:u32,

	/// Declared DTO families.
	pub Families:Vec<Family>,
}

use serde::Deserialize;

use crate::Derive::DTO::Manifest::Family::Struct as Family;
