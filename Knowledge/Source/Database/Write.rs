//! # Knowledge::Database::Write: write one canonical record and commit
//!
//! ## Contract
//!
//! - `Fn(&Type, Table, Key, Value) -> Result::Type<()>`: inserts one record and
//!   commits before returning.
//! - `MUST` commit every write before returning; a failure returns
//!   `Enum::Knowledge`.
//!
//! ## Limits
//!
//! - Does not serialize or validate records; callers supply canonical bytes.

impl KnowledgeDatabase {
	/// Write one canonical record and commit before returning.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when the transaction cannot start, the table
	/// cannot be opened, the insert fails, or the commit fails.
	pub fn Write(
		&self,

		Table: TableDefinition<'static, &'static str, &'static [u8]>,

		Key: &str,

		Value: &[u8],
	) -> Result::ErrorResultType<()> {
		let Transaction = self
			.Inner
			.begin_write()
			.map_err(|Each| RuntimeErrorEnum::Knowledge(format!("{Each}")))?;

		{
			let mut Each = Transaction.open_table(Table).map_err(|Each| {
				RuntimeErrorEnum::Knowledge(format!("{Each}"))
			})?;

			Each.insert(Key, Value).map_err(|Each| {
				RuntimeErrorEnum::Knowledge(format!("{Each}"))
			})?;
		}

		Transaction
			.commit()
			.map_err(|Each| RuntimeErrorEnum::Knowledge(format!("{Each}")))
	}
}

use redb::{ReadableDatabase, ReadableTable, TableDefinition};
use ::Generator::Runtime::Error::{Result, RuntimeErrorEnum};

use super::KnowledgeDatabase;
