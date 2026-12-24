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
	let Text = Read(LandRoot, VineRpcPath)?;

	let Rows = Table(&Text, VineRpcPath, "HANDLERS").map_err(Enum::Manifest)?;

	Ok(Rows.iter().map(|Row| Cell(Row, "Shape")).collect())
}

use std::path::Path;

use crate::Derive::Transport::Extract::Path::VineRpc::Const as VineRpcPath;
use crate::Derive::Transport::Extract::Source::Cell::Fn as Cell;
use crate::Derive::Transport::Extract::Source::Read::Fn as Read;
use crate::Derive::Transport::Extract::Source::Table::Fn as Table;
use crate::Runtime::Error::{Enum, Result::Type};
