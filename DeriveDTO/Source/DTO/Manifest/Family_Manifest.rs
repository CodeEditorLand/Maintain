//! # DeriveDTO::DTO::Manifest::Family_Manifest: The typed Common family manifest.
//!
//! ## Contract
//!
//! - `Struct`: The Common family manifest built from the typed family table.
//! - `Schema`: The manifest schema version.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// The manifest schema version.
pub const Schema:u32 = 1;

/// The Common family manifest.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Manifest schema version.
	pub Schema:u32,

	/// Declared DTO families.
	pub Families:Vec<Family>,
}

use crate::DTO::Manifest::Family::Struct as Family;
