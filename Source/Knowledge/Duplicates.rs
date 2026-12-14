//! # Knowledge::Duplicates: two names for one thing
//!
//! ## What this is
//!
//! Groups every published artefact by digest and reports the digests that appear
//! under more than one key.
//!
//! ## Why it exists
//!
//! Keying artefacts by `Element/Kind` makes a duplicate *claim* impossible - a second
//! publish replaces the first. It does not make duplicate *content* impossible: two
//! Elements can publish the same bytes under different names and nothing complains.
//! This is the query that complains.
//!
//! ## What it refuses
//!
//! - A digest of `absent`: a record whose bytes are missing is not a duplicate, it is
//!   a broken record, and counting it as shared would hide that.
//! - An empty store: reported as an error, because "no duplicates" and "nothing was
//!   ever published" are different answers.

use std::collections::BTreeMap;
use std::path::Path;

use crate::Knowledge::Ask;
use Knowledge::Table;

/// One digest claimed by more than one key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
	pub Digest:String,

	pub Keys:Vec<String>,
}

/// Find digests shared by more than one key.
pub fn Fn(Store:&Path) -> Result<Vec<Group>, String> {
	let Artefacts = Ask::Fn(Store, None)?;

	let mut ByDigest:BTreeMap<String, Vec<String>> = BTreeMap::new();

	for Each in Artefacts {
		if Each.Digest == "absent" || Each.Digest.is_empty() {
			continue;
		}

		ByDigest
			.entry(Each.Digest.clone())
			.or_default()
			.push(Each.Key());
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