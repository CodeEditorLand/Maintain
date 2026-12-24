//! # Knowledge::Reader::Metadata: the metadata record this database was opened with
//!
//! ## Contract
//!
//! - `Fn(&Type) -> &Metadata::Type`: returns the metadata the database was
//!   opened with.
//!
//! ## Limits
//!
//! - Reads the handle only; does not re-read the database.

use super::Type;

use super::super::Record::Metadata;

impl Type {
	/// The metadata record this database was opened with.
	pub fn Metadata(&self) -> &Metadata::Type { &self.Metadata }
}
