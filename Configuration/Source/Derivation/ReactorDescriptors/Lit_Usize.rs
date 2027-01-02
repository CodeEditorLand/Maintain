//! # Derivation::ReactorDescriptors::Lit_Usize: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Lit_Usize` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Integer literal value of an expression.
pub(super) fn Fn(Expression: &syn::Expr) -> Option<usize> {
	match Expression {
		syn::Expr::Lit(Literal) => {
			match &Literal.lit {
				syn::Lit::Int(Value) => Value.base10_parse::<usize>().ok(),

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
