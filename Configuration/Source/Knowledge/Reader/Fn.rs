//! # Knowledge::Reader::Fn: open a database read-only and validate its metadata
//!
//! ## Contract
//!
//! - `Fn(Path, Scope::Enum) -> Result::Type<Type>`: opens a database read-only,
//!   reads and decodes its metadata record, checks its schema and scope, and
//!   returns a handle only when both match.
//! - Refuses a missing metadata record, a metadata record that does not decode,
//!   a schema mismatch, or a scope mismatch (mechanism: `Result` returns
//!   `Enum::Knowledge`).
//!
//! ## Limits
//!
//! - Does not validate records in tables beyond the metadata check.

/// Open a database read-only and validate its metadata.
///
/// # Errors
///
/// Returns `Enum::Knowledge` when the database cannot be opened, the metadata
/// record is absent or does not decode, or its schema or scope differs from the
/// requested one.
pub fn Fn(
	Path:&Path,

	Scope:Scope::Enum,
) -> ::Generator::Runtime::Error::Result::Type<Type> {
	let Store = ReadOnly::Type::Open(Path)?;

	let Bytes = M!(Take_Some_Or(
		Store.Read(
			Table::Foundation::Identity::Metadata::Const,
			Table::Foundation::Identity::MetadataKey::Const
		)?,
		Each,
		{
			return Err(Enum::Knowledge(format!(
				"{}: no metadata record; the file cannot state its schema or \
				 scope",
				Path.display()
			)));
		}
	));

	let Metadata:Metadata::Type =
		M!(Take_Ok(serde_json::from_slice(&Bytes), Each, Each, {
			return Err(Enum::Knowledge(format!(
				"{}: metadata does not decode: {Each}",
				Path.display()
			)));
		}));

	match Metadata.Schema == Schema::Const {
		true => {},

		false => {
			return Err(Enum::Knowledge(format!(
				"{}: schema `{}` is not `{}`",
				Path.display(),
				Metadata.Schema,
				Schema::Const
			)));
		},
	}

	match Metadata.Scope == Scope.Text() {
		true => {},

		false => {
			return Err(Enum::Knowledge(format!(
				"{}: scope `{}` was opened as `{}`",
				Path.display(),
				Metadata.Scope,
				Scope.Text()
			)));
		},
	}

	use ::Generator::Runtime::Error::Enum;

	Ok(Type { Metadata, Store })
}

use std::path::Path;

use Tabular::Storage::Table;

use super::{
	super::{
		ReadOnly,
		Record::{Metadata, Schema},
		Scope,
	},
	Type,
};
