//! # Derivation::ReactorDescriptors::Path_Text: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Path_Text` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Dotted path text of one parsed path.
pub(super) fn Fn(Path: &syn::Path) -> String {
	Path.segments
		.iter()
		.map(|Segment| Segment.ident.to_string())
		.collect::<Vec<_>>()
		.join("::")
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
