//! # Derivation::ReactorDescriptors::Call_Last_Ident: one helper leaf of the Reactor descriptor derivation
//!
//! ## Contract
//!
//! - `Fn`: the former `ReactorDescriptors::Call_Last_Ident` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ReactorDescriptors` router; derived rows are unchanged.

/// Last path segment identifier of a call's callee (for example
/// `Contract::Request()` → `Request`).
pub(super) fn Fn(Expression: &syn::Expr) -> Option<String> {
	match Expression {
		syn::Expr::Call(Call) => Path_Last_Ident(&Call.func),

		_ => None,
	}
}


use super::Path_Last_Ident::Fn as Path_Last_Ident;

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
