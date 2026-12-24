//! # Derive::Implementation::Parse::Prefixes: Every `starts_with("...")` prefix literal in a source text.
//!
//! ## Contract
//!
//! - `Fn`: Every `starts_with("...")` prefix literal in a source text.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Parse`; the parent module owns the shared contract.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use crate::Derive::Implementation::Derive::Fn::Fn;

/// Every `starts_with("...")` prefix literal in a source text.
pub(crate) fn Fn(Text:&str) -> BTreeSet<String> {
	let Marker = "starts_with(\"";

	let mut Out:BTreeSet<String> = BTreeSet::new();

	for Part in Text.split(Marker).skip(1) {
		if let Some(End) = Part.find('"') {
			Out.insert(Part[..End].to_string());
		}
	}

	Out
}
