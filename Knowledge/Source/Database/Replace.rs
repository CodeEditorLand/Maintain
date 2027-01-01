//! # Knowledge::Database::Replace: publish a complete record set
//!
//! ## Contract
//!
//! - `Fn(&Type, Table, Entries) -> Result::Type<()>`: empties the named tables
//!   and inserts entries in one transaction.
//!
//! ## Limits
//!
//! - Does not validate the entries; callers supply canonical bytes.

impl KnowledgeDatabase {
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

		Table: &[TableDefinition<'static, &'static str, &'static [u8]>],

		Entries: &[(
			TableDefinition<'static, &'static str, &'static [u8]>,
			&str,
			&[u8],
		)],
	) -> Result::ErrorResultType<()> {
		let Transaction = self
			.Inner
			.begin_write()
			.map_err(|Each| RuntimeErrorEnum::Knowledge(format!("{Each}")))?;

		{
			for One in Table {
				let mut Each =
					Transaction.open_table(*One).map_err(|Each| {
						RuntimeErrorEnum::Knowledge(format!("{Each}"))
					})?;

				Each.retain(|_, _| false).map_err(|Each| {
					RuntimeErrorEnum::Knowledge(format!("{Each}"))
				})?;
			}

			for (Table, Key, Value) in Entries {
				let mut Each =
					Transaction.open_table(*Table).map_err(|Each| {
						RuntimeErrorEnum::Knowledge(format!("{Each}"))
					})?;

				Each.insert(*Key, *Value).map_err(|Each| {
					RuntimeErrorEnum::Knowledge(format!("{Each}"))
				})?;
			}
		}

		Transaction
			.commit()
			.map_err(|Each| RuntimeErrorEnum::Knowledge(format!("{Each}")))
	}
}

use redb::{ReadableDatabase, ReadableTable, TableDefinition};
use ::Generator::Runtime::Error::{Result, RuntimeErrorEnum};

use super::KnowledgeDatabase;
