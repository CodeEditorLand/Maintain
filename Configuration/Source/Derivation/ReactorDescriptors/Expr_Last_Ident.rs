//! # Derivation::ReactorDescriptors::Expr_Last_Ident: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Expr_Last_Ident` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Last path segment identifier of a path-bodied match arm.
pub(super) fn Fn(Expression: &syn::Expr) -> Option<String> {
	match Expression {
		syn::Expr::Path(Path) => {
			Path.path.segments.last().map(|Segment| Segment.ident.to_string())
		},

		syn::Expr::Paren(Paren) => Expr_Last_Ident(&Paren.expr),

		_ => None,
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
