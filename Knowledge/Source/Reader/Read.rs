//! # Knowledge::Reader::Read: read one canonical record
//!
//! ## Contract
//!
//! - `Fn(&Type, Table, Key) -> Result::Type<Option<Vec<u8>>>`: reads one
//!   canonical record through the read-only handle.
//!
//! ## Limits
//!
//! - Propagates the read error from `ReadOnly::KnowledgeReadOnly::Read`.

impl KnowledgeReader {
	/// Read one canonical record through the read-only handle.
	///
	/// # Errors
	///
	/// Propagates the read error from `ReadOnly::KnowledgeReadOnly::Read`.
	pub fn Read(
		&self,

		Table: redb::TableDefinition<'static, &'static str, &'static [u8]>,

		Key: &str,
	) -> ::Generator::Runtime::Error::Result::ErrorResultType<Option<Vec<u8>>>
	{
		self.Store.Read(Table, Key)
	}
}

use super::KnowledgeReader;
