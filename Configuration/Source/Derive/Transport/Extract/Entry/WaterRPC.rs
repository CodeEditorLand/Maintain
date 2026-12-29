//! # Derive::Transport::Extract::Entry::WaterRPC: Read the generated Water RPC tables.
//!
//! ## Contract
//!
//! - `Fn`: read the generated Water RPC tables.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Entry`; the parent module owns
//!   the shared contract.

/// Read the generated Water RPC tables.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the file is unreadable, does not parse or a
/// table is missing.
pub fn Fn(LandRoot:&Path) -> Type<WaterRPC> {
	let Text = Read(LandRoot, WaterRPCPath)?;

	let Read_Rows = |Name:&str| -> Type<Vec<RPCRow>> {
		let Rows = Table(&Text, WaterRPCPath, Name).map_err(Enum::Manifest)?;

		Ok(Rows
			.iter()
			.map(|Row| {
				RPCRow {
					Surface:Cell(Row, "Surface"),

					Shape:Cell(Row, "Shape"),

					Method:Cell(Row, "Method"),

					Reason:Cell(Row, "Reason"),
				}
			})
			.collect())
	};

	Ok(WaterRPC {
		Handlers:Read_Rows("HANDLERS")?,

		Methods:Read_Rows("METHODS")?,

		Dispatch:Read_Rows("DISPATCH")?,

		Gaps:Read_Rows("GAPS")?,
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Derive::Transport::Extract::{
		Path::WaterRPC::Const as WaterRPCPath,
		Record::{RPCRow::Struct as RPCRow, WaterRPC::Struct as WaterRPC},
		Source::{Cell::Fn as Cell, Read::Fn as Read, Table::Fn as Table},
	},
};
