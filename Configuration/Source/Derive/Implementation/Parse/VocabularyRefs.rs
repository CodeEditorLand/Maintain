//! # Derive::Implementation::Parse::VocabularyRefs: Every `Store::Foundation::Vocabulary::IPC::<Name>` reference in a source text.
//!
//! ## Contract
//!
//! - `Fn`: Every `Store::Foundation::Vocabulary::IPC::<Name>` reference in a source text.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Parse`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Every `Store::Foundation::Vocabulary::IPC::<Name>` reference in a source text.
pub(crate) fn Fn(Text:&str) -> BTreeSet<String> {
	let Marker = "Store::Foundation::Vocabulary::IPC::";

	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Part in Text.split(Marker).skip(1) {
		let Name:String = Part
			.chars()
			.take_while(|Each| Each.is_ascii_alphanumeric() || *Each == '_')
			.collect();

		if !Name.is_empty() {
			Out.insert(Name);
		}
	}

	Out
}
