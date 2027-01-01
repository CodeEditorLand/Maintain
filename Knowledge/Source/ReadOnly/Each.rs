//! # Knowledge::ReadOnly::Each: read every record in one table
//!
//! ## Contract
//!
//! - `Fn(&Type, Table) -> Result::Type<Vec<(String, Vec<u8>)>>`: reads every
//!   key and bytes in a table.
//!
//! ## Limits
//!
//! - Maps every redb failure to `Enum::Knowledge` text, losing the typed cause.

impl KnowledgeReadOnly {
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

		Table: TableDefinition<'static, &'static str, &'static [u8]>,
	) -> Result::ErrorResultType<Vec<(String, Vec<u8>)>> {
		let Transaction = self
			.Inner
			.begin_read()
			.map_err(|Each| RuntimeErrorEnum::Knowledge(format!("{Each}")))?;

		let Each = Transaction
			.open_table(Table)
			.map_err(|Each| RuntimeErrorEnum::Knowledge(format!("{Each}")))?;

		let Range = Each
			.iter()
			.map_err(|Each| RuntimeErrorEnum::Knowledge(format!("{Each}")))?;

		let mut Pairs: Vec<(String, Vec<u8>)> = Vec::new();

		for Entry in Range {
			let (Key, Value) = Entry.map_err(|Each| {
				RuntimeErrorEnum::Knowledge(format!("{Each}"))
			})?;

			Pairs.push((Key.value().to_string(), Value.value().to_vec()));
		}

		Ok(Pairs)
	}
}

use redb::{ReadableDatabase, ReadableTable, TableDefinition};
use ::Generator::Runtime::Error::{Result, RuntimeErrorEnum};

use super::KnowledgeReadOnly;
