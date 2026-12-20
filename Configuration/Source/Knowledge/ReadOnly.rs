//! # Knowledge::ReadOnly: one file, opened without the right to write
//!
//! ## Contract
//!
//! - `Open(Path) -> Result::Type<Type>`: opens an existing database read-only
//!   with integrity checking enabled on open.
//! - `Each(&self, Table) -> Result::Type<Vec<(String, Vec<u8>)>>`: reads every
//!   key and bytes in a table.
//! - `Read(&self, Table, Key) -> Result::Type<Option<Vec<u8>>>`: returns one
//!   record's bytes, or `None` when absent.
//! - `MUST NOT` expose any write or commit method (mechanism: type has only
//!   read methods).
//! - Refuses a missing or corrupt file when `open_read_only` fails (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not validate a record schema or metadata; `Reader::Fn` owns that
//!   check.
//! - Maps every redb failure to `Enum::Knowledge` text, losing the typed cause.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable, TableDefinition};

use crate::Runtime::Error::{Enum, Result};

/// One open knowledge database, without the right to write.
pub struct Type {

	Inner:redb::ReadOnlyDatabase,
}

impl Type {

	/// Open an existing database read-only, verifying its integrity.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when the file is missing, corrupt, or cannot
	/// be opened read-only.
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
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when the read transaction or table cannot be
	/// opened, or an entry cannot be read.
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

		let Range =
			Each.iter().map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		let mut Pairs:Vec<(String, Vec<u8>)> = Vec::new();

		for Entry in Range {
			let (Key, Value) =
				Entry.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

			Pairs.push((Key.value().to_string(), Value.value().to_vec()));
		}

		Ok(Pairs)
	}

	/// Read one canonical record, or `None` when the key is absent.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when the read transaction or table cannot be
	/// opened, or the key lookup fails.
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
