//! # Derive::Relay::Record::Table: The extracted table and fallback sets.
//!
//! ## Contract
//!
//! - `RecordTable`: The extracted table and fallback sets.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Relay::Record`; the parent module owns the shared
//!   contract.

/// The extracted table and fallback sets.
#[derive(Clone)]
pub struct RecordTable {
	/// Every `MainThreadMethodTable` row in declaration order.
	pub Entry: Vec<Entry::RecordEntryRow>,

	/// The explicit generated legacy wire rows (`MainThreadLegacyWireRows`).
	pub Legacy: BBTreeMap<String, String>,

	/// The shapes whose unmapped `$method` calls use the `$scm:` prefix.
	pub SCMSurfaces: BBTreeSet<String>,

	/// The stripped method names that fall back to `<Shape>.<name>`.
	pub Ambiguous: BBTreeSet<String>,
}

#[path = "Table/Extractor.rs"]
pub mod Extractor;

#[path = "Table/Fn.rs"]
pub mod Fn;

#[path = "Table/ReadDeclaration.rs"]
pub mod ReadDeclaration;

#[path = "Table/ReadSet.rs"]
pub mod ReadSet;

#[path = "Table/ReadTable.rs"]
pub mod ReadTable;

// Canonical DeriveRecordTable Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordTableKind,
	"DeriveRecordTable",
	RecordTable,
	Columns = ["Entry", "Legacy", "SCMSurfaces", "Ambiguous"]
);

/// Canonical Container row for one RecordTable.
pub type RecordTableContainer = Carrier::Row<RecordTableKind>;

impl RecordTable {
	/// Wraps this RecordTable row as one canonical Container row.
	pub fn As_Container(&self) -> RecordTableContainer {
		RecordTableContainer::From_Body(
			String::from("DeriveRecordTable"),
			self.clone(),
		)
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Relay::Record::Entry;
