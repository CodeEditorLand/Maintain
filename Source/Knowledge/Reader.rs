//! # Knowledge::Reader: a Plan that states what it is, or a refusal
//!
//! ## What this is
//!
//! The validated entry point: open a database read-only, read the metadata
//! record, check its schema and scope against what the caller asked for, and
//! hand back a handle only when both agree.
//!
//! ## Why it exists
//!
//! A file that cannot name its schema or its scope is not a Plan, and a reader
//! that opened it anyway would interpret one construction's records as
//! another's. The check belongs at the open, where it can still be refused
//! cheaply, not at the first read that happens to disagree.
//!
//! ## What it refuses
//!
//! - A database with no metadata: a file that cannot state what it is.
//! - A schema this build does not define: an unsupported version, named.
//! - A scope the caller did not ask for: a Map read as a Plan.
//! - A metadata record that does not decode: corruption is not reinterpreted.

use std::path::Path;

use Knowledge::Table;

use super::{
	ReadOnly,
	Record::{Metadata, SCHEMA},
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
	pub fn Each(
		&self,

		Table:redb::TableDefinition<'static, &'static str, &'static [u8]>,
	) -> crate::Runtime::Error::Result::Type<Vec<(String, Vec<u8>)>> {
		self.Store.Each(Table)
	}

	/// Read one canonical record through the read-only handle.
	pub fn Read(
		&self,

		Table:redb::TableDefinition<'static, &'static str, &'static [u8]>,

		Key:&str,
	) -> crate::Runtime::Error::Result::Type<Option<Vec<u8>>> {
		self.Store.Read(Table, Key)
	}
}

/// Open a database read-only and validate its metadata.
pub fn Fn(
	Path:&Path,

	Scope:Scope::Enum,
) -> crate::Runtime::Error::Result::Type<Type> {
	use crate::Runtime::Error::Enum;

	let Store = ReadOnly::Type::Open(Path)?;

	let Bytes = match Store.Read(Table::Metadata, Table::MetadataKey)? {
		Some(Each) => Each,

		None => {
			return Err(Enum::Knowledge(format!(
				"{}: no metadata record; the file cannot state its schema or \
				 scope",
				Path.display()
			)));
		},
	};

	let Metadata:Metadata::Type = match serde_json::from_slice(&Bytes) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(Enum::Knowledge(format!(
				"{}: metadata does not decode: {Each}",
				Path.display()
			)));
		},
	};

	match Metadata.Schema == SCHEMA {
		true => {},

		false => {
			return Err(Enum::Knowledge(format!(
				"{}: schema `{}` is not `{SCHEMA}`",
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

	Ok(Type { Store, Metadata })
}
