//! # Knowledge::Database: one file, one writer, read-only readers
//!
//! ## Contract
//!
//! - `Type::Fn(Path) -> Result::Type<Type>`: creates a database at `Path`.
//! - `Type::Open(Path) -> Result::Type<Type>`: opens an existing database at
//!   `Path`.
//! - `Type::Write(&self, Table, Key, Value) -> Result::Type<()>`: inserts one
//!   record and commits before returning.
//! - `Type::Publish(&self, Entries) -> Result::Type<()>`: inserts a record set
//!   and commits once.
//! - `Type::Replace(&self, Table, Entries) -> Result::Type<()>`: empties the
//!   named tables and inserts entries in one transaction.
//! - `Type::Read(&self, Table, Key) -> Result::Type<Option<Vec<u8>>>`: returns
//!   the bytes, or `None` when the key is absent.
//! - `MUST` commit every write before returning; a failure returns
//!   `Enum::Knowledge`.
//! - `MUST NOT` own a record schema; keys are `&str` and values are `&[u8]`
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Does not serialize or validate records; callers supply canonical bytes.
//! - Does not enforce a process-wide single writer beyond redb's own file
//!   semantics.
//! - Maps every redb failure to `Enum::Knowledge` text, losing the typed cause.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable, TableDefinition};

use crate::Runtime::Error::{Enum, Result};

/// One open knowledge database.
pub struct Type {

	Inner:redb::Database,
}

impl Type {

	/// Create a database at this path.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when redb cannot create the database.
	pub fn Fn(Path:&Path) -> Result::Type<Type> {
		let Inner = redb::Database::create(Path)
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		Ok(Type { Inner })
	}

	/// Open an existing database at this path.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when redb cannot open the database.
	pub fn Open(Path:&Path) -> Result::Type<Type> {
		let Inner = redb::Database::open(Path)
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		Ok(Type { Inner })
	}

	/// Write one canonical record and commit before returning.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when the transaction cannot start, the table
	/// cannot be opened, the insert fails, or the commit fails.
	pub fn Write(
		&self,

		Table:TableDefinition<'static, &'static str, &'static [u8]>,

		Key:&str,

		Value:&[u8],
	) -> Result::Type<()> {
		let Transaction = self
			.Inner
			.begin_write()
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		{
			let mut Each = Transaction
				.open_table(Table)
				.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

			Each.insert(Key, Value)
				.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;
		}

		Transaction.commit().map_err(|Each| Enum::Knowledge(format!("{Each}")))
	}

	/// Write a record set and commit once, so a reader sees all of it or none.
	///
	/// Publication is the unit: two records written separately can be observed
	/// between the two commits, and an interrupted run leaves half a Plan.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when the transaction cannot start, a table
	/// cannot be opened, an insert fails, or the commit fails.
	pub fn Publish(
		&self,

		Entries:&[(
			TableDefinition<'static, &'static str, &'static [u8]>,

			&str,

			&[u8],
		)],
	) -> Result::Type<()> {
		let Transaction = self
			.Inner
			.begin_write()
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		{
			for (Table, Key, Value) in Entries {
				let mut Each = Transaction
					.open_table(*Table)
					.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

				Each.insert(*Key, *Value)
					.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;
			}
		}

		Transaction.commit().map_err(|Each| Enum::Knowledge(format!("{Each}")))
	}

	/// Publish a **complete** record set: every table named here is emptied
	/// before the new records are written, in the same transaction.
	///
	/// This is the difference between "add these records" and "this is the
	/// whole Plan". A stale key surviving a regeneration is a record the
	/// selection no longer contains, and a receipt could then be satisfied by
	/// evidence about something the Plan does not select.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when the transaction cannot start, a table
	/// cannot be opened or emptied, an insert fails, or the commit fails.
	pub fn Replace(
		&self,

		Table:&[TableDefinition<'static, &'static str, &'static [u8]>],

		Entries:&[(
			TableDefinition<'static, &'static str, &'static [u8]>,

			&str,

			&[u8],
		)],
	) -> Result::Type<()> {
		let Transaction = self
			.Inner
			.begin_write()
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		{
			for One in Table {
				let mut Each = Transaction
					.open_table(*One)
					.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

				Each.retain(|_, _| false)
					.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;
			}

			for (Table, Key, Value) in Entries {
				let mut Each = Transaction
					.open_table(*Table)
					.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

				Each.insert(*Key, *Value)
					.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;
			}
		}

		Transaction.commit().map_err(|Each| Enum::Knowledge(format!("{Each}")))
	}

	/// Read one canonical record, or `None` when the key is absent.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when the read transaction cannot start, the
	/// table cannot be opened, or the key lookup fails.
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
