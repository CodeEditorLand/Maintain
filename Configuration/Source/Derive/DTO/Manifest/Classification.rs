//! # Derive::DTO::Manifest::Classification: The Mountain classification manifest.
//!
//! ## Contract
//!
//! - `Struct`: The Mountain classification manifest.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Manifest`; the parent module owns the shared contract.

use serde::Deserialize;

use crate::Derive::DTO::Manifest::Mapped::Struct as Mapped;

use crate::Derive::DTO::Manifest::Pending::Struct as Pending;

use crate::Derive::DTO::Manifest::Allow::Struct as Allow;

/// The Mountain classification manifest.
#[derive(Debug, Clone, Deserialize)]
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
