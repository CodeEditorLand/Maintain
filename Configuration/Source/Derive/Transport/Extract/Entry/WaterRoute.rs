//! # Derive::Transport::Extract::Entry::WaterRoute: Read the generated Water route rows.
//!
//! ## Contract
//!
//! - `Fn`: read the generated Water route rows.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Entry`; the parent module owns
//!   the shared contract.

/// Read the generated Water route rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the file is unreadable, does not parse or the
/// `ROUTES` table is missing.
pub fn Fn(LandRoot:&Path) -> Type<Vec<RouteRow>> {
	let Text = Read(LandRoot, WaterRoutePath)?;

	let Rows =
		Table(&Text, WaterRoutePath, "ROUTES").map_err(Enum::Manifest)?;

	Ok(Rows
		.iter()
		.map(|Row| {
			RouteRow {
				ID:Cell(Row, "ID"),

				Kind:Cell(Row, "Kind"),

				Transport:Cell(Row, "Transport"),

				Route:Cell(Row, "Route"),
			}
		})
		.collect())
}

use std::path::Path;

use crate::Derive::Transport::Extract::Path::WaterRoute::Const as WaterRoutePath;
use crate::Derive::Transport::Extract::Record::RouteRow::Struct as RouteRow;
use crate::Derive::Transport::Extract::Source::Cell::Fn as Cell;
use crate::Derive::Transport::Extract::Source::Read::Fn as Read;
use crate::Derive::Transport::Extract::Source::Table::Fn as Table;
use crate::Runtime::Error::{Enum, Result::Type};
