//! # Knowledge::Database: one file, one writer, read-only readers
//!
//! ## What this is
//!
//! The storage boundary over one redb file: create or open it, write one
//! record or one record set in a single committed transaction, and read one
//! record back as bytes.
//!
//! ## Why it exists
//!
//! A knowledge record is only durable if the commit is the unit - a write that
//! returns before the transaction commits would let a reader see a record the
//! writer believes it stored. Keeping the transaction inside this one type is
//! what makes "the Map has one authorised writer" a property of the code
//! rather than a rule someone remembers.
//!
//! ## What it refuses
//!
//! - A write without a commit: the transaction is committed before the call
//!   returns, or the call returns the failure.
//! - A typed value: records cross this boundary as canonical bytes, so the
//!   storage engine never owns the schema.
//! - A second writer: one handle per file, and every write goes through it.
//! - A silent absence: a missing key is `None`, never an empty record.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable, TableDefinition};

use crate::Runtime::Error::{Enum, Result};

/// One open knowledge database.
pub struct Type {
	Inner:redb::Database,
}

impl Type {
	/// Create a database at this path.
	pub fn Fn(Path:&Path) -> Result::Type<Type> {
		let Inner = redb::Database::create(Path)
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		Ok(Type { Inner })
	}

	/// Open an existing database at this path.
	pub fn Open(Path:&Path) -> Result::Type<Type> {
		let Inner = redb::Database::open(Path)
			.map_err(|Each| Enum::Knowledge(format!("{Each}")))?;

		Ok(Type { Inner })
	}

	/// Write one canonical record and commit before returning.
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
	pub fn Replace(
		&self,

		Tables:&[TableDefinition<'static, &'static str, &'static [u8]>],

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
			for Table in Tables {
				let mut Each = Transaction
					.open_table(*Table)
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
