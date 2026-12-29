//! # Derive::Transport::Extract::Entry::VineShapes: Read the Vine RPC handler shapes.
//!
//! ## Contract
//!
//! - `Fn`: read the Vine RPC handler shapes.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Entry`; the parent module owns
//!   the shared contract.

/// Read the Vine RPC handler shapes.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the file is unreadable, does not parse or
/// the `HANDLERS` table is missing.
pub fn Fn(LandRoot:&Path) -> Type<Vec<String>> {
	let Text = Read(LandRoot, VineRPCPath)?;

	let Rows = Table(&Text, VineRPCPath, "HANDLERS").map_err(Enum::Manifest)?;

	Ok(Rows.iter().map(|Row| Cell(Row, "Shape")).collect())
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Derive::Transport::Extract::{
		Path::VineRPC::Const as VineRPCPath,
		Source::{Cell::Fn as Cell, Read::Fn as Read, Table::Fn as Table},
	},
};
