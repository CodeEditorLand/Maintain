//! # Derivation::ReactorDescriptors::Bool_Lit: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Bool_Lit` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Boolean literal value of an expression.
pub(super) fn Fn(Expression: &syn::Expr) -> Option<bool> {
	match Expression {
		syn::Expr::Lit(Literal) => {
			match &Literal.lit {
				syn::Lit::Bool(Value) => Some(Value.value),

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
