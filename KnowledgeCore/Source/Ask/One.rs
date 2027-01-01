//! # Knowledge::Ask::One: find one artefact by element and kind
//!
//! ## Contract
//!
//! - `Fn(Store, Element, Kind) -> Result<Record::Artefact::RecordArtefact,
//!   String>`: returns one artefact by element and kind through the keyed
//!   `Store::Runtime::Ask::One::Fn`, or an error naming the missing pair.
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
/// Returns the store error from `Store::Runtime::Ask::One::Fn` (an absent or
/// unreadable store, or a malformed record), or a message naming the missing
/// `Element/Kind` pair.
pub fn One(
	Store: &Path,

	Element: &str,

	Kind: &str,
) -> Result<Record::Artefact::RecordArtefact, String> {
	Store::Runtime::Ask::One::Fn(Store, Element, Kind)?
		.as_ref()
		.map(Row::Fn)
		.ok_or_else(|| format!("no artefact published for `{Element}/{Kind}`"))
}

use std::path::Path;

use ::Knowledge::Record;

use super::Row;
