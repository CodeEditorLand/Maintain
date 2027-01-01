//! # Knowledge::Reader::Metadata: the metadata record this database was opened with
//!
//! ## Contract
//!
//! - `Fn(&Type) -> &Metadata::RecordMetadata`: returns the metadata the database was
//!   opened with.
//!
//! ## Limits
//!
//! - Reads the handle only; does not re-read the database.

impl KnowledgeReader {

	/// The metadata record this database was opened with.
	pub fn Metadata(&self) -> &Metadata::RecordMetadata { &self.Metadata }
}

use crate::Record::Metadata;

use super::KnowledgeReader;
