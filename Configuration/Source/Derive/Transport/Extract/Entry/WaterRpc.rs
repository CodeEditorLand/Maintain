//! # Derive::Transport::Extract::Entry::WaterRpc: Read the generated Water RPC tables.
//!
//! ## Contract
//!
//! - `Fn`: read the generated Water RPC tables.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Transport::Extract::Entry`; the parent module owns
//!   the shared contract.

use std::path::Path;

use crate::Derive::Transport::Extract::Path::WaterRpc::Const as WaterRpcPath;
use crate::Derive::Transport::Extract::Record::RpcRow::Struct as RpcRow;
use crate::Derive::Transport::Extract::Record::WaterRpc::Struct as WaterRpc;
use crate::Derive::Transport::Extract::Source::Cell::Fn as Cell;
use crate::Derive::Transport::Extract::Source::Read::Fn as Read;
use crate::Derive::Transport::Extract::Source::Table::Fn as Table;
use crate::Runtime::Error::{Enum, Result::Type};

/// Read the generated Water RPC tables.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the file is unreadable, does not parse or a
/// table is missing.
pub fn Fn(LandRoot:&Path) -> Type<WaterRpc> {
	let Text = Read(LandRoot, WaterRpcPath)?;

	let Read_Rows = |Name:&str| -> Type<Vec<RpcRow>> {
		let Rows = Table(&Text, WaterRpcPath, Name).map_err(Enum::Manifest)?;

		Ok(Rows
			.iter()
			.map(|Row| {
				RpcRow {
					Surface:Cell(Row, "Surface"),

					Shape:Cell(Row, "Shape"),

					Method:Cell(Row, "Method"),

					Reason:Cell(Row, "Reason"),
				}
			})
			.collect())
	};

	Ok(WaterRpc {
		Handlers:Read_Rows("HANDLERS")?,

		Methods:Read_Rows("METHODS")?,

		Dispatch:Read_Rows("DISPATCH")?,

		Gaps:Read_Rows("GAPS")?,
	})
}
