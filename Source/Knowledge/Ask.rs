//! # Knowledge::Ask: what an Element is given when it polls the store
//!
//! ## What this is
//!
//! The one function an Element calls to learn what exists: every published artefact,
//! or only those published by one Element. It reads; it never writes.
//!
//! ## Why it exists
//!
//! Today an Element learns about a sibling by spelling a path and hoping. This is the
//! alternative: one call, one answer, with the digest attached - and the answer is
//! the same for every Element, so there is nothing to keep in sync.
//!
//! ## What it refuses
//!
//! - An absent store: an Element that cannot read the store must be told so, not
//!   handed an empty list. "No knowledge" and "knowledge says nothing" are different
//!   answers, and confusing them is how a build proceeds on nothing.
//! - A malformed record: a row that cannot be parsed is reported, never skipped -
//!   a silently skipped artefact is a consumer that thinks it has everything.

use std::path::Path;

use crate::Knowledge::{ReadOnly, Record, Table};
use Knowledge::Table;

/// Read every artefact record, or only one Element's.
pub fn Fn(Store:&Path, Element:Option<&str>) -> Result<Vec<Record::Artefact::Type>, String> {
	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing has published yet",
			Store.display()
		));
	}

	let Store_ = ReadOnly::Type::Open(Store).map_err(|Each| format!("{Each}"))?;

	// An absent table and an empty table are the same answer here: nothing has been
	// published. The store's *existence* is still required above, so "no store" and
	// "no artefacts" stay different answers.
	let Rows = Store_.Each(Table::Artefact).unwrap_or_default();

	let mut Out:Vec<Record::Artefact::Type> = Vec::with_capacity(Rows.len());

	for (Key, Bytes) in Rows {
		let Artefact:Record::Artefact::Type = serde_json::from_slice(&Bytes)
			.map_err(|Each| format!("artefact `{Key}` is unreadable: {Each}"))?;

		if let Some(Wanted) = Element {
			if Artefact.Element != Wanted {
				continue;
			}
		}

		Out.push(Artefact);
	}

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}

/// Find one artefact by element and kind, which is what a consumer usually wants.
pub fn One(
	Store:&Path,

	Element:&str,

	Kind:&str,
) -> Result<Record::Artefact::Type, String> {
	let Key = format!("{Element}/{Kind}");

	Fn(Store, Some(Element))?
		.into_iter()
		.find(|Each| Each.Key() == Key)
		.ok_or_else(|| format!("no artefact published for `{Key}`"))
}