//! # Knowledge::Publish: an Element says what it made, into the store
//!
//! ## Contract
//!
//! - `Fn(Store, Element, Kind, At, Variant, Round) ->
//!   Result<Record::Artefact::Type, String>`: delegates digesting and writing
//!   to `Store::Publish::Fn` and returns the artefact record with the caller's
//!   `Round` and the record schema.
//! - `MUST` use `Store::Publish::Fn` as the only digest and store writer.
//! - Refuses an empty element or kind, an absent address, or an address outside
//!   the Land root when `Store::Publish::Fn` returns `Err` (mechanism:
//!   `Result<_, String>`).
//!
//! ## Limits
//!
//! - Does not compute or validate the digest itself; `Store::Publish::Fn` owns
//!   that.
//! - Does not verify the caller's `Round`; it copies the value into the
//!   returned record.
//! - Does not serialize JSON here; the returned record is a typed value.

use std::path::Path;

use Tabular::Table;

use Identity::Digest;

use crate::{
	Knowledge::{Database, Record},
	Verify::Replay,
};

/// Publish one artefact and return the record that was written.
///
/// The digest and the write are `Store::Publish`'s: a second implementation of
/// "what is this artefact's identity" is the duplication this workspace keeps
/// removing.
///
/// # Errors
///
/// Returns the error from `Store::Publish::Fn` when the element or kind is
/// empty, the address is absent or outside the Land root, or the write fails.
pub fn Fn(
	Store:&Path,

	Element:&str,

	Kind:&str,

	At:&str,

	Variant:&str,

	Round:u64,
) -> Result<Record::Artefact::Type, String> {

	let Published = Store::Publish::Fn(Store, Element, Kind, At, Variant)?;

	Ok(Record::Artefact::Type {
		At:Published.At,

		Digest:Published.Digest,

		Element:Published.Element,

		Kind:Published.Kind,

		Round,

		Schema:Record::Artefact::Schema.to_string(),

		Variant:Published.Variant,
	})
}
