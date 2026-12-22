//! # Knowledge::Reader: a Plan that states what it is, or a refusal
//!
//! ## Contract
//!
//! - `Fn(Path, Scope::Enum) -> Result::Type<Type>`: opens a database read-only,
//!   reads and decodes its metadata record, checks its schema and scope, and
//!   returns a handle only when both match.
//! - `Type::Metadata(&self) -> &Metadata::Type`: returns the metadata the
//!   database was opened with.
//! - `Type::Each(&self, Table) -> Result::Type<Vec<(String, Vec<u8>)>>` and
//!   `Type::Read(&self, Table, Key) -> Result::Type<Option<Vec<u8>>>`: read
//!   through the read-only handle.
//! - Refuses a missing metadata record, a metadata record that does not decode,
//!   a schema mismatch, or a scope mismatch (mechanism: `Result` returns
//!   `Enum::Knowledge`).
//!
//! ## Limits
//!
//! - Does not validate records in tables beyond the metadata check.
//! - Has no write method; the handle is read-only (`ReadOnly::Type`).
//!
//! Cohesive mechanism: `Type` is the validated handle `Fn` returns; its methods
//! read through the same `ReadOnly` store.

use std::path::Path;

use Tabular::Table;

use super::{
	ReadOnly,
	Record::{Metadata, Schema},
	Scope,
};

/// One opened database, with the metadata that names it.
pub struct Type {

	Store:ReadOnly::Type,

	Metadata:Metadata::Type,
}

impl Type {

	/// The metadata record this database was opened with.
	pub fn Metadata(&self) -> &Metadata::Type { &self.Metadata }

	/// Read every record in one table through the read-only handle.
	///
	/// # Errors
	///
	/// Propagates the read error from `ReadOnly::Type::Each`.
	pub fn Each(
		&self,

		Table:redb::TableDefinition<'static, &'static str, &'static [u8]>,
	) -> crate::Runtime::Error::Result::Type<Vec<(String, Vec<u8>)>> {
		self.Store.Each(Table)
	}

	/// Read one canonical record through the read-only handle.
	///
	/// # Errors
	///
	/// Propagates the read error from `ReadOnly::Type::Read`.
	pub fn Read(
		&self,

		Table:redb::TableDefinition<'static, &'static str, &'static [u8]>,

		Key:&str,
	) -> crate::Runtime::Error::Result::Type<Option<Vec<u8>>> {
		self.Store.Read(Table, Key)
	}
}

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
) -> crate::Runtime::Error::Result::Type<Type> {

	use crate::Runtime::Error::Enum;

	let Store = ReadOnly::Type::Open(Path)?;

	let Bytes = M!(Take_Some_Or(
		Store.Read(Table::Metadata, Table::MetadataKey)?,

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

	match Metadata.Schema == Schema {
		true => {},

		false => {
			return Err(Enum::Knowledge(format!(
				"{}: schema `{}` is not `{Schema}`",

				Path.display(),

				Metadata.Schema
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

	Ok(Type { Metadata, Store })
}
