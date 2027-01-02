//! # Derivation::ReactorDescriptors::Str_Lit: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Str_Lit` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// String literal value of an expression.
pub(super) fn Fn(Expression: &syn::Expr) -> Option<String> {
	match Expression {
		syn::Expr::Lit(Literal) => {
			match &Literal.lit {
				syn::Lit::Str(Text) => Some(Text.value()),

				_ => None,
			}
		},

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
