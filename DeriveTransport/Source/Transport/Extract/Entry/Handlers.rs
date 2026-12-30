//! # DeriveTransport::Transport::Extract::Entry::Handlers: Read the typed HandlerRegistry table rows.
//!
//! ## Contract
//!
//! - `Fn`: read the `HANDLERS` rows of the typed `HandlerRegistry.rs` table.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Entry`; the parent module owns
//!   the shared contract.

/// Read the typed HandlerRegistry table rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the table is unreadable, does not parse or
/// has no `HANDLERS` const.
pub fn Fn(LandRoot:&Path) -> Type<Vec<Handler>> {
	let Text = Read(LandRoot, HandlerRegistryPath)?;

	let Rows = Table(&Text, HandlerRegistryPath, "HANDLERS")
		.map_err(Enum::Manifest)?;

	Ok(Rows
		.iter()
		.map(|Row| {
			Handler {
				FunctionName:Cell(Row, "FunctionName"),

				WireName:Cell(Row, "WireName"),

				File:Cell(Row, "File"),

				Module:Cell(Row, "Module"),
			}
		})
		.collect())
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};

use crate::Transport::Extract::{
	Path::HandlerRegistry::Const as HandlerRegistryPath,
	Record::Handler::Struct as Handler,
	Source::{Cell::Fn as Cell, Read::Fn as Read, Table::Fn as Table},
};
