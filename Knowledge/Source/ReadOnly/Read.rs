//! # Knowledge::ReadOnly::Read: read one canonical record
//!
//! ## Contract
//!
//! - `Fn(&Type, Table, Key) -> Result::Type<Option<Vec<u8>>>`: returns one
//!   record's bytes, or `None` when absent.
//!
//! ## Limits
//!
//! - Maps every redb failure to `Enum::Knowledge` text, losing the typed cause.

impl KnowledgeReadOnly {
	/// Read one canonical record, or `None` when the key is absent.
	///
	/// # Errors
	///
	/// Returns `Enum::Knowledge` when the read transaction or table cannot be
	/// opened, or the key lookup fails.
	pub fn Read(
		&self,

		Table: TableDefinition<'static, &'static str, &'static [u8]>,

		Key: &str,
	) -> Result::ErrorResultType<Option<Vec<u8>>> {
		let Transaction = self
			.Inner
			.begin_read()
			.map_err(|Each| RuntimeErrorEnum::Knowledge(format!("{Each}")))?;

		let Each = Transaction
			.open_table(Table)
			.map_err(|Each| RuntimeErrorEnum::Knowledge(format!("{Each}")))?;

		match Each
			.get(Key)
			.map_err(|Each| RuntimeErrorEnum::Knowledge(format!("{Each}")))?
		{
			Some(Guard) => Ok(Some(Guard.value().to_vec())),

			None => Ok(None),
		}
	}
}

use redb::{ReadableDatabase, ReadableTable, TableDefinition};
use ::Generator::Runtime::Error::{Result, RuntimeErrorEnum};

use super::KnowledgeReadOnly;
