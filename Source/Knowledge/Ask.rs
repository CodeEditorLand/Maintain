//! # Knowledge::Ask: what an Element is given when it polls the store
//!
//! ## What this is
//!
//! The one function an Element calls to learn what exists: every published
//! artefact, or only those published by one Element. It reads; it never writes.
//!
//! ## Why it exists
//!
//! Today an Element learns about a sibling by spelling a path and hoping. This
//! is the alternative: one call, one answer, with the digest attached - and the
//! answer is the same for every Element, so there is nothing to keep in sync.
//!
//! The rows are captured once and the question is answered by the tracked
//! query in `Store::Query::Artefact`, so the graph lives below every Element
//! and a second question over the same capture is memoised.
//!
//! ## What it refuses
//!
//! - An absent store: an Element that cannot read the store must be told so,
//!   not handed an empty list. "No knowledge" and "knowledge says nothing" are
//!   different answers, and confusing them is how a build proceeds on nothing.
//! - A malformed record: a row that cannot be parsed is reported, never skipped
//!   - a silently skipped artefact is a consumer that thinks it has everything.

use std::path::Path;

use crate::Knowledge::Record;

/// Re-shape one store row into the record the CLI prints.
fn Row(Each:&Store::Publish::Published) -> Record::Artefact::Type {
	Record::Artefact::Type {
		Schema:Record::Artefact::SCHEMA.to_string(),

		Element:Each.Element.clone(),

		Kind:Each.Kind.clone(),

		At:Each.At.clone(),

		Digest:Each.Digest.clone(),

		Variant:Each.Variant.clone(),

		Round:0,
	}
}

/// Read every artefact record, or only one Element's.
pub fn Fn(
	Store:&Path,

	Element:Option<&str>,
) -> Result<Vec<Record::Artefact::Type>, String> {
	let Database = Store::Query::Database::Store::default();

	let Rows = Store::Ask::Fn(Store)?;

	let Input = Store::Query::Tables::Struct::new(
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
pub fn One(
	Store:&Path,

	Element:&str,

	Kind:&str,
) -> Result<Record::Artefact::Type, String> {
	let Database = Store::Query::Database::Store::default();

	let Rows = Store::Ask::Fn(Store)?;

	let Input = Store::Query::Tables::Struct::new(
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
