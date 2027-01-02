//! # Derivation::ReactorDescriptors::Path_Last_Ident: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Path_Last_Ident` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Last path segment identifier of a path expression.
pub(super) fn Fn(Expression: &syn::Expr) -> Option<String> {
	match Unwrap_Reference(Expression) {
		syn::Expr::Path(Path) => {
			Path.path.segments.last().map(|Segment| Segment.ident.to_string())
		},

		_ => None,
	}
}


use super::Unwrap_Reference::Fn as Unwrap_Reference;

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
