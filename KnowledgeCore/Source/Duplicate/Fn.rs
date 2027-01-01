//! # Knowledge::Duplicate::Fn: find digests shared by more than one key
//!
//! ## Contract
//!
//! - `Fn(Store) -> Result<Vec<Group::DuplicateGroup>, String>`: groups
//!   published artefacts by digest through `Ask::Fn` and returns digests
//!   claimed by more than one key, each group with its keys sorted.
//! - `MUST` ignore `Digest` values equal to `absent` or empty; they are broken
//!   records, not shared content.
//! - Refuses an absent or unreadable store (mechanism: `Result<_, String>` from
//!   `Ask::Fn`).
//!
//! ## Limits
//!
//! - An existing store with no artefacts returns an empty list, not an error.
//! - Group order is by each group's first key, not by digest.

/// Find digests shared by more than one key.
///
/// # Errors
///
/// Returns the store error from `Ask::Fn` when the store is absent or a
/// record is malformed.
pub fn Fn(Store: &Path) -> Result<Vec<Group::DuplicateGroup>, String> {
	let Artefacts = Ask::Fn::Fn(Store, None)?;

	let mut ByDigest: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Each in Artefacts {
		if Each.Digest == "absent" || Each.Digest.is_empty() {
			continue;
		}

		ByDigest.entry(Each.Digest.clone()).or_default().push(Each.Key());
	}

	let mut Out: Vec<Group::DuplicateGroup> = ByDigest
		.into_iter()
		.filter(|(_, Keys)| Keys.len() > 1)
		.map(|(Digest, mut Keys)| {
			Keys.sort();

			Group::DuplicateGroup { Digest, Keys }
		})
		.collect();

	Out.sort_by(|A, B| A.Keys.first().cmp(&B.Keys.first()));

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::Ask;
use super::Group;
