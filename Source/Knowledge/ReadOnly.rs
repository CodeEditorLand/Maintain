//! # Knowledge::ReadOnly: one file, opened without the right to write
//!
//! ## What this is
//!
//! A read-only handle over one knowledge database: the file is opened with an
//! integrity check, and every read goes through a transaction that cannot
//! commit.
//!
//! ## Why it exists
//!
//! A consumer must not be able to rewrite the Plan it was given, and the type
//! is what enforces that: there is no write method here, so "the reader opens
//! the Plan read-only" is a property of the API rather than a promise in a
//! document.
//!
//! ## What it refuses
//!
//! - A missing file: opening a path that is not a database is an error, never
//!   an empty store.
//! - A corrupt file: the open verifies the file's structure, so corruption is
//!   reported at the boundary rather than at the first read that touches it.
//! - A write: this type has no method that can commit.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable, TableDefinition};

use crate::Runtime::Error::{Enum, Result};

/// One open knowledge database, without the right to write.
pub struct Type {
	Inner:redb::ReadOnlyDatabase,
}

impl Type {
	/// Open an existing database read-only, verifying its integrity.
	pub fn Open(Path:&Path) -> Result::Type<Type> {
		let mut Builder = redb::Builder::new();

		Builder.set_check_integrity_on_open(true);

		let Inner = Builder
			.open_read_only(Path)
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		Ok(Type { Inner })
	}

	/// Read every record in one table, as key and bytes.
	///
	/// A reconciliation needs the whole table: the keys are content digests, so
	/// a reader that does not already hold them cannot ask for them.
	pub fn Each(
		&self,

		Table:TableDefinition<'static, &'static str, &'static [u8]>,
	) -> Result::Type<Vec<(String, Vec<u8>)>> {
		let Transaction = self
			.Inner
			.begin_read()
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		let Each = Transaction
			.open_table(Table)
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		let Range = Each
			.iter()
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		let mut Pairs:Vec<(String, Vec<u8>)> = Vec::new();

		for Entry in Range {
			let (Key, Value) =
				Entry.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

			Pairs.push((Key.value().to_string(), Value.value().to_vec()));
		}

		Ok(Pairs)
	}

	/// Read one canonical record, or `None` when the key is absent.
	pub fn Read(
		&self,

		Table:TableDefinition<'static, &'static str, &'static [u8]>,

		Key:&str,
	) -> Result::Type<Option<Vec<u8>>> {
		let Transaction = self
			.Inner
			.begin_read()
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		let Each = Transaction
			.open_table(Table)
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		let Value =
			Each.get(Key).map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		match Value {
			Some(Guard) => Ok(Some(Guard.value().to_vec())),

			None => Ok(None),
		}
	}
}
