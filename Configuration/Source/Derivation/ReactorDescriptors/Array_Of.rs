//! # Derivation::ReactorDescriptors::Array_Of: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Array_Of` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Unwrap a reference and require an array expression.
pub(super) fn Fn(Expression: &syn::Expr) -> Result<&syn::ExprArray, String> {
	match Unwrap_Reference(Expression) {
		syn::Expr::Array(Array) => Ok(Array),

		_ => Err(String::from("expected an array expression")),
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
