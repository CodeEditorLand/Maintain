//! # Knowledge::Ask: what an Element is given when it polls the store
//!
//! ## Contract
//!
//! - `Fn(Store, Element) -> Result<Vec<Record::Artefact::Type>, String>`: reads
//!   every published artefact, or only one Element's, through `Store::Ask` and
//!   `Store::Query::Artefact::All`.
//! - `One(Store, Element, Kind) -> Result<Record::Artefact::Type, String>`:
//!   returns one artefact by element and kind, or an error naming the missing
//!   pair.
//! - `MUST` read only; neither function writes to the store.
//! - Refuses an absent or unreadable store and a malformed record (mechanism:
//!   `Result<_, String>` from `Store::Ask` or the query).
//! - Refuses a missing `Element`/`Kind` pair in `One` (mechanism: `Result<_,
//!   String>`).
//!
//! ## Limits
//!
//! - Does not verify an artefact's bytes against its recorded digest; it
//!   returns the store row.
//! - `Row` sets `Round` to `0` and the record's `Schema` to
//!   `Record::Artefact::Schema`; it does not preserve a stored round.
//!
//! Implementation detail: `Row` is used by `Fn` and `One` alone.
//!
//! Cohesive mechanism: `Fn` and `One` share the artefact read path and row
//! shaper.

use std::path::Path;

use crate::Knowledge::Record;

/// Re-shape one store row into the record the CLI prints, setting `Round` to 0.
fn Row(Each:&Store::Publish::Published) -> Record::Artefact::Type {

	Record::Artefact::Type {
		At:Each.At.clone(),

		Digest:Each.Digest.clone(),

		Element:Each.Element.clone(),

		Kind:Each.Kind.clone(),

		Round:0,

		Schema:Record::Artefact::Schema.to_string(),

		Variant:Each.Variant.clone(),
	}
}

/// Read every artefact record, or only one Element's.
///
/// # Errors
///
/// Returns the store error from `Store::Ask` or the artefact query, including
/// an absent store or a malformed record.
pub fn Fn(
	Store:&Path,

	Element:Option<&str>,
) -> Result<Vec<Record::Artefact::Type>, String> {

	let Database = Store::Query::Database::Store::default();

	let Rows = Store::Ask::Fn(Store)?;

	let Input = Store::Query::Table::Struct::new(
		&Database,

		Vec::new(),

		Vec::new(),

		Rows,
	);

	let mut Out:Vec<Record::Artefact::Type> =
		Store::Query::Artefact::All(&Database, Input).iter().map(Row).collect();

	match Element {
		Some(Wanted) => {
			Out.retain(|Each| Each.Element == Wanted);
		},

		None => {},
	}

	Ok(Out)
}

/// Find one artefact by element and kind, which is what a consumer usually
/// wants.
///
/// # Errors
///
/// Returns the store error from `Store::Ask` or the artefact query, or a
/// message naming the missing `Element/Kind` pair.
pub fn One(
	Store:&Path,

	Element:&str,

	Kind:&str,
) -> Result<Record::Artefact::Type, String> {

	let Database = Store::Query::Database::Store::default();

	let Rows = Store::Ask::Fn(Store)?;

	let Input = Store::Query::Table::Struct::new(
		&Database,

		Vec::new(),

		Vec::new(),

		Rows,
	);

	Store::Query::Artefact::One(
		&Database,

		Input,

		Element.to_owned(),

		Kind.to_owned(),
	)
	.as_ref()
	.map(Row)
	.ok_or_else(|| format!("no artefact published for `{Element}/{Kind}`"))
}
