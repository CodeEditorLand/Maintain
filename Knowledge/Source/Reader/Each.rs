//! # Knowledge::Reader::Each: read every record in one table
//!
//! ## Contract
//!
//! - `Fn(&Type, Table) -> Result::Type<Vec<(String, Vec<u8>)>>`: reads every
//!   key and bytes in a table through the read-only handle.
//!
//! ## Limits
//!
//! - Propagates the read error from `ReadOnly::KnowledgeReadOnly::Each`.

impl KnowledgeReader {
	/// Read every record in one table through the read-only handle.
	///
	/// # Errors
	///
	/// Propagates the read error from `ReadOnly::KnowledgeReadOnly::Each`.
	pub fn Each(
		&self,

		Table: redb::TableDefinition<'static, &'static str, &'static [u8]>,
	) -> ::Generator::Runtime::Error::Result::ErrorResultType<
		Vec<(String, Vec<u8>)>,
	> {
		self.Store.Each(Table)
	}
}

use super::KnowledgeReader;
