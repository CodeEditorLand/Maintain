//! # Knowledge::Database::Publish: write a record set and commit once
//!
//! ## Contract
//!
//! - `Fn(&Type, Entries) -> Result::Type<()>`: inserts a record set and commits
//!   once.
//!
//! ## Limits
//!
//! - Publication is the unit; two records written separately can be observed
//!   between the two commits.

impl KnowledgeDatabase {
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
