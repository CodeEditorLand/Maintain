//! # Derive::DTO::Manifest::Classification: The typed Mountain classification manifest.
//!
//! ## Contract
//!
//! - `Struct`: The Mountain classification manifest built from the typed
//!   classification tables.
//! - `Schema`: The manifest schema version.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Manifest`; the parent module owns the shared
//!   contract.

/// The manifest schema version.
pub const Schema:u32 = 1;

/// The Mountain classification manifest.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Manifest schema version.
	pub Schema:u32,

	/// Wire types mapped to a Common DTO.
	pub Mapped:Vec<Mapped>,

	/// Wire types that still need a Common DTO.
	pub Pending:Vec<Pending>,

	/// Internal state/config serde types that stay authored.
	pub Allow:Vec<Allow>,
}

use crate::Derive::DTO::Manifest::{
	Allow::Struct as Allow,
	Mapped::Struct as Mapped,
	Pending::Struct as Pending,
};
