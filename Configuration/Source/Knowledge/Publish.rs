//! # Knowledge::Publish: an Element says what it made, into the store
//!
//! ## Contract
//!
//! - `Fn(Store, Element, Kind, At, Variant, Round) ->
//!   Result<Record::Artefact::Type, String>`: delegates digesting and writing
//!   to `Store::Runtime::Publish::Fn` and returns the artefact record with the
//!   caller's `Round` and the record schema.
//! - `MUST` use `Store::Runtime::Publish::Fn` as the only digest and store
//!   writer.
//! - Refuses an empty element or kind, an absent address, or an address outside
//!   the Land root when `Store::Runtime::Publish::Fn` returns `Err` (mechanism:
//!   `Result<_, String>`).
//!
//! ## Limits
//!
//! - Does not compute or validate the digest itself;
//!   `Store::Runtime::Publish::Fn` owns that.
//! - Does not verify the caller's `Round`; it copies the value into the
//!   returned record.
//! - Does not serialize JSON here; the returned record is a typed value.

/// Publish one artefact and return the record that was written.
///
/// The digest and the write are `Store::Runtime::Publish::Fn`'s: a second
/// implementation of "what is this artefact's identity" is the duplication this
/// workspace keeps removing.
///
/// # Errors
///
/// Returns the error from `Store::Runtime::Publish::Fn` when the element or
/// kind is empty, the address is absent or outside the Land root, or the write
/// fails.
pub fn Fn(
	Store:&Path,

	Element:&str,

	Kind:&str,

	At:&str,

	Variant:&str,

	Round:u64,
) -> Result<Record::Artefact::Type, String> {

	let Published =
		Store::Runtime::Publish::Fn(Store, Element, Kind, At, Variant)?;

	Ok(Record::Artefact::Type {
		At:Published.At,

		Digest:Published.Digest,

		Element:Published.Element,

		Kind:Published.Kind,

		Round,

		Schema:Record::Artefact::Schema::Const.to_string(),

		Variant:Published.Variant,
	})
}

use std::path::Path;

use Tabular::Storage::Table;

use Identity::Digest;

use crate::{
	Knowledge::{Database, Record},
	Verify::Replay,
};
