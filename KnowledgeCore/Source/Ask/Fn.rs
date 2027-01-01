//! # Knowledge::Ask::Fn: read every artefact record
//!
//! ## Contract
//!
//! - `Fn(Store, Element) -> Result<Vec<Record::Artefact::RecordArtefact>,
//!   String>`: reads every published artefact, or only one Element's, through
//!   `Store::Runtime::Ask::Fn` and `Store::Inventory::Query::Artefact::All`.
//! - `MUST` read only; does not write to the store.
//! - Refuses an absent or unreadable store and a malformed record (mechanism:
//!   `Result<_, String>` from `Store::Runtime::Ask::Fn` or the query).
//!
//! ## Limits
//!
//! - Does not verify an artefact's bytes against its recorded digest; it
//!   returns the store row.

/// Read every artefact record, or only one Element's.
///
/// # Errors
///
/// Returns the store error from `Store::Runtime::Ask::Fn` or the artefact
/// query, including an absent store or a malformed record.
pub fn Fn(
	Store: &Path,

	Element: Option<&str>,
) -> Result<Vec<Record::Artefact::RecordArtefact>, String> {
	let Database =
		Store::Inventory::Query::Database::Store::DatabaseStoreRow::default();

	let Rows = Store::Runtime::Ask::Fn(Store)?;

	let Input = Store::Inventory::Query::Table::QueryTable::new(
		&Database,
		Vec::new(),
		Vec::new(),
		Rows,
	);

	let mut Out: Vec<Record::Artefact::RecordArtefact> =
		Store::Inventory::Query::Artefact::All::Fn(&Database, Input)
			.iter()
			.map(Row::Fn)
			.collect();

	match Element {
		Some(Wanted) => {
			Out.retain(|Each| Each.Element == Wanted);
		},

		None => {},
	}

	Ok(Out)
}

use std::path::Path;

use ::Knowledge::Record;

use super::Row;
