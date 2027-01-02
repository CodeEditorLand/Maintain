//! # Derivation::ReactorDescriptors::Unwrap_Reference: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Unwrap_Reference` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Unwrap `&` references.
pub(super) fn Fn(Expression: &syn::Expr) -> &syn::Expr {
	match Expression {
		syn::Expr::Reference(Value) => Unwrap_Reference(&Value.expr),

		_ => Expression,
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
