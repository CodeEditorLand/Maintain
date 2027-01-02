//! # Derivation::ReactorDescriptors::Pattern_Names: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Pattern_Names` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Every variant named by one match pattern (or-patterns flattened; wildcards
/// yield no names).
pub(super) fn Fn(Pattern: &syn::Pat) -> Vec<String> {
	match Pattern {
		syn::Pat::Ident(Each) => vec![Each.ident.to_string()],

		syn::Pat::Path(Each) => {
			Each.path
				.segments
				.last()
				.map(|Segment| Segment.ident.to_string())
				.into_iter()
				.collect()
		},

		syn::Pat::Or(Each) => {
			Each.cases.iter().flat_map(Pattern_Names).collect()
		},

		syn::Pat::Paren(Each) => Pattern_Names(&Each.pat),

		_ => Vec::new(),
	}
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Certificate,
	Context,
	Domain as Derivation_Domain,
	Error,
	Fingerprint,
	Severity,
};
