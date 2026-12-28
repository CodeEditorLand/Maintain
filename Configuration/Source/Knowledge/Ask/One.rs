//! # Knowledge::Ask::One: find one artefact by element and kind
//!
//! ## Contract
//!
//! - `Fn(Store, Element, Kind) -> Result<Record::Artefact::Type, String>`:
//!   returns one artefact by element and kind, or an error naming the missing
//!   pair.
//! - `MUST` read only; does not write to the store.
//! - Refuses a missing `Element`/`Kind` pair (mechanism: `Result<_, String>`).
//!
//! ## Limits
//!
//! - Does not verify an artefact's bytes against its recorded digest.

/// Find one artefact by element and kind, which is what a consumer usually
/// wants.
///
/// # Errors
///
/// Returns the store error from `Store::Runtime::Ask::Fn` or the artefact
/// query, or a message naming the missing `Element/Kind` pair.
pub fn One(
	Store:&Path,

	Element:&str,

	Kind:&str,
) -> Result<Record::Artefact::Type, String> {

	let Database = Store::Inventory::Query::Database::Store::Struct::default();

	let Rows = Store::Runtime::Ask::Fn(Store)?;

	let Input = Store::Inventory::Query::Table::Struct::new(
		&Database,

		Vec::new(),

		Vec::new(),

		Rows,
	);

	Store::Inventory::Query::Artefact::One::Fn(
		&Database,

		Input,

		Element.to_owned(),

		Kind.to_owned(),
	)
	.as_ref()
	.map(Row::Fn)
	.ok_or_else(|| format!("no artefact published for `{Element}/{Kind}`"))
}

use std::path::Path;

use crate::Knowledge::Record;

use super::Row;
