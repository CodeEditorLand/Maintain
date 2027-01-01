//! # DeriveTransport::Transport::Extract::Entry::Protocol: Read the derived ExtHostRPC protocol rows from the knowledge store
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Type<Protocol>`: read the typed
//!   `Store::Derived::Kind::Protocol` rows from `<LandRoot>/<StorePath>` and
//!   split them by `RowKind` into the handler, method, dispatch and gap
//!   `RPCRow`s; `Summary` rows are skipped.
//! - Refuses an unreadable or malformed store, an empty derived Protocol table,
//!   a row with an unknown `RowKind`, and a row missing a required `Surface`,
//!   `Shape`, `Method` or `Reason` text cell as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveTransport::Transport::Extract::Entry`; the parent
//!   module owns the shared contract.

/// Read the derived ExtHostRPC protocol rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the derived Protocol rows are absent,
/// unreadable, malformed or carry an unknown row kind.
pub fn Fn(LandRoot: &Path) -> ErrorResultType<Protocol> {
	let Store_Path = LandRoot.join(StorePath::Const);

	let Rows = Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::Protocol,
	)
	.map_err(|Why| {
		RuntimeErrorEnum::Manifest(format!(
			"transport: derived Protocol rows: {Why}"
		))
	})?;

	if Rows.is_empty() {
		return Err(RuntimeErrorEnum::Manifest(String::from(
			"transport: derived Protocol rows are absent from Target/Knowledge.redb; run `Maintain Codegen Protocol`",
		)));
	}

	let mut Out = Protocol::default();

	for Row in &Rows {
		let Row_Kind =
			Cell(Row, "RowKind").map_err(RuntimeErrorEnum::Manifest)?;

		match Row_Kind.as_str() {
			"Handler" => {
				Out.Handlers.push(RPCRow {
					Surface: Required(Row, "Surface")?,

					Shape: Required(Row, "Shape")?,

					Method: String::new(),

					Reason: String::new(),
				});
			},

			"Method" => {
				Out.Methods.push(RPCRow {
					Surface: Required(Row, "Surface")?,

					Shape: Required(Row, "Shape")?,

					Method: Required(Row, "Method")?,

					Reason: String::new(),
				});
			},

			"Dispatch" => {
				Out.Dispatch.push(RPCRow {
					Surface: Required(Row, "Surface")?,

					Shape: Required(Row, "Shape")?,

					Method: Required(Row, "Method")?,

					Reason: String::new(),
				});
			},

			"Gap" => {
				Out.Gaps.push(RPCRow {
					Surface: Required(Row, "Surface")?,

					Shape: Required(Row, "Shape")?,

					Method: String::new(),

					Reason: Required(Row, "Reason")?,
				});
			},

			"Summary" => {},

			Other => {
				return Err(RuntimeErrorEnum::Manifest(format!(
					"transport: derived Protocol row `{}` has unknown RowKind `{Other}`",
					Row.Key
				)));
			},
		}
	}

	Ok(Out)
}

fn Cell(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> Result<String, String> {
	let Some(Column) = Row.Values.iter().find(|Each| Each.Name == Name) else {
		return Err(format!(
			"derived Protocol row `{}` has no `{Name}` column",
			Row.Key
		));
	};

	match &Column.Value {
		Store::Derived::Value::DerivedValueEnum::Text(Text) => Ok(Text.clone()),

		_ => {
			Err(format!(
				"derived Protocol row `{}` column `{Name}` is not text",
				Row.Key
			))
		},
	}
}

fn Required(
	Row: &Store::Derived::Row::DerivedRowType,

	Name: &str,
) -> ErrorResultType<String> {
	Cell(Row, Name).map_err(RuntimeErrorEnum::Manifest)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Transport::{
	Extract::Record::{
		Protocol::RecordProtocol as Protocol,
		RPCRow::RecordRPCRow as RPCRow,
	},
	Path::StorePath,
};
