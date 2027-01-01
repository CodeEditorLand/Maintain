//! # DeriveChannel::Channel::Extract::RouteTable::Predicates: Read the prefix strings of the `Predicate` constant.
//!
//! ## Contract
//!
//! - `Fn`: read the prefix strings of the `Predicate` constant.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::RouteTable`; the parent
//!   module owns the shared contract.

/// Read the prefix strings of the `Predicate` constant.
pub fn Fn(
	Expression: &syn::Expr,

	Path: &str,
) -> Result<Vec<Predicate::ProjectPredicateRow>, Vec<String>> {
	let Array = ::Derive::Table::Array::Fn(Expression, Path)?;

	let mut Out: Vec<Predicate::ProjectPredicateRow> = Vec::new();

	for Each in &Array.elems {
		match ::Derive::Table::Str::Fn(Each) {
			Some(Prefix) => Out.push(Predicate::ProjectPredicateRow { Prefix }),

			None => {
				return Err(vec![format!(
					"{Path}: predicate row is not a string"
				)]);
			},
		}
	}

	Ok(Out)
}

use crate::Channel::Project::Predicate;
