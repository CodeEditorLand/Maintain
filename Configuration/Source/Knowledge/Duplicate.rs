//! # Knowledge::Duplicate: two names for one thing
//!
//! ## Contract
//!
//! - `Fn(Store) -> Result<Vec<Group>, String>`: groups published artefacts by
//!   digest through `Ask::Fn` and returns digests claimed by more than one key,
//!   each group with its keys sorted.
//! - `MUST` ignore `Digest` values equal to `absent` or empty; they are broken
//!   records, not shared content.
//! - Refuses an absent or unreadable store (mechanism: `Result<_, String>` from
//!   `Ask::Fn`).
//!
//! ## Limits
//!
//! - An existing store with no artefacts returns an empty list, not an error.
//! - Does not report a broken record whose digest is `absent`; it skips it.
//! - Group order is by each group's first key, not by digest.
//!
//! Cohesive mechanism: `Group` is the result shape of `Fn`; both share the
//! duplicate-report contract.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use Tabular::Table;

use crate::Knowledge::Ask;

/// One digest claimed by more than one key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {

	/// The digest shared by more than one key.
	pub Digest:String,

	/// Every artefact key claiming that digest, sorted.
	pub Keys:Vec<String>,
}

/// Find digests shared by more than one key.
///
/// # Errors
///
/// Returns the store error from `Ask::Fn` when the store is absent or a record
/// is malformed.
pub fn Fn(Store:&Path) -> Result<Vec<Group>, String> {

	let Artefacts = Ask::Fn(Store, None)?;

	let mut ByDigest:BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Each in Artefacts {
		if Each.Digest == "absent" || Each.Digest.is_empty() {
			continue;
		}

		ByDigest.entry(Each.Digest.clone()).or_default().push(Each.Key());
	}

	let mut Out:Vec<Group> = ByDigest
		.into_iter()
		.filter(|(_, Keys)| Keys.len() > 1)
		.map(|(Digest, mut Keys)| {
			Keys.sort();

			Group { Digest, Keys }
		})
		.collect();

	Out.sort_by(|A, B| A.Keys.first().cmp(&B.Keys.first()));

	Ok(Out)
}
