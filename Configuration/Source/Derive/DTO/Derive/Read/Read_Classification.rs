//! # Derive::DTO::Derive::Read::Read_Classification: Read the Mountain classification manifest.
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Result<Classification, String>`: build the Mountain
//!   classification manifest from the typed Mapped, Pending and Allow tables.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Derive::Read`; the parent module owns the shared
//!   contract.

/// Read the Mountain classification manifest.
///
/// # Errors
///
/// Returns a refusal when the typed tables cannot be read.
pub fn Fn(_LandRoot:&Path) -> Result<Classification, String> {
	Ok(Classification {
		Schema:Schema,
		Mapped:Mapped_Table.to_vec(),
		Pending:Pending_Table.to_vec(),
		Allow:Allow_Table.to_vec(),
	})
}

use std::path::Path;

use crate::Derive::DTO::Manifest::{
	Allow::{Const as Allow_Table, Struct as Allow},
	Classification::{Schema, Struct as Classification},
	Mapped::{Const as Mapped_Table, Struct as Mapped},
	Pending::{Const as Pending_Table, Struct as Pending},
};
