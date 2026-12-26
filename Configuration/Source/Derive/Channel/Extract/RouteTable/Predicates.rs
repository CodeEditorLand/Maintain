//! # Derive::Channel::Extract::RouteTable::Predicates: Read the prefix strings of the `Predicate` constant.
//!
//! ## Contract
//!
//! - `Fn`: read the prefix strings of the `Predicate` constant.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Channel::Extract::RouteTable`; the parent module owns
//!   the shared contract.

/// Read the prefix strings of the `Predicate` constant.
pub(crate) fn Fn(
	Expression:&syn::Expr,

	Path:&str,
) -> Result<Vec<Predicate::Struct>, Vec<String>> {

	let Array = crate::Derive::Table::Array::Fn(Expression, Path)?;

	let mut Out:Vec<Predicate::Struct> = Vec::new();

	for Each in &Array.elems {
		match crate::Derive::Table::Str::Fn(Each) {
			Some(Prefix) => Out.push(Predicate::Struct { Prefix }),

			None => {
				return Err(vec![format!(
					"{Path}: predicate row is not a string"
				)]);
			},
		}
	}

	Ok(Out)
}

use crate::Derive::Channel::Project::Predicate;
