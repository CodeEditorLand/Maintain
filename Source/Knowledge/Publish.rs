//! # Knowledge::Publish: an Element says what it made, into the store
//!
//! ## What this is
//!
//! Digests everything at an address and writes one `Artefact` record for it. No
//! JSON: the record is the declaration, and the store is the only medium.
//!
//! ## Why it exists
//!
//! A producer is the only thing that knows what it produced. Letting it write that
//! fact once - with a digest - removes the convention where a consumer guesses a
//! path and discovers the guess was wrong at package time.
//!
//! ## What it refuses
//!
//! - An absent address: publishing a path nothing produced is a phantom mapping,
//!   and it is refused here rather than discovered by a failing bundle.
//! - A record without a digest: bytes that cannot be checked are not an artefact,
//!   they are a directory name.

use std::path::Path;

use crate::Identity::Digest;
use crate::Knowledge::{Database, Record};
use Store::Table;
use crate::Verify::Replay;

/// Publish one artefact and return the record that was written.
///
/// The digest and the write are `Store::Publish`'s: a second implementation of "what
/// is this artefact's identity" is the duplication this workspace keeps removing.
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
		Schema:Record::Artefact::SCHEMA.to_string(),

		Element:Published.Element,

		Kind:Published.Kind,

		At:Published.At,

		Digest:Published.Digest,

		Variant:Published.Variant,

		Round,
	})
}
